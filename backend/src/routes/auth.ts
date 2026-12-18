import { zValidator } from "@hono/zod-validator";
import { and, or } from "@prisma/orm-postgres/orm-client";
import { Hono } from "hono";
import { z } from "zod";
import { signAuthToken, type AuthUserRole } from "../lib/jwt";
import { hashPassword, verifyPassword } from "../lib/password";
import { uuidParamSchema } from "../lib/validation";
import {
  createRequireAuthMiddleware,
  requireAdmin,
  type AuthVariables,
  type SessionUser,
  type UserRecord,
} from "../middleware/session";

export interface StoredUser extends UserRecord {
  passwordHash: string;
}

export interface CreateUserInput {
  email: string;
  username: string;
  passwordHash: string;
  name?: string | null;
  lastname?: string | null;
  role: AuthUserRole;
}

export interface UpdateUserInput {
  email?: string;
  username?: string;
  name?: string | null;
  lastname?: string | null;
  passwordHash?: string;
  role?: AuthUserRole;
  isActive?: boolean;
}

export interface AuthRepo {
  findByIdentifier(identifier: string): Promise<StoredUser | null>;
  findById(id: string): Promise<UserRecord | null>;
  findStoredById(id: string): Promise<StoredUser | null>;
  findConflict(email: string, username: string): Promise<boolean>;
  findConflictExcluding(email: string, username: string, excludeUserId: string): Promise<boolean>;
  listUsers(): Promise<UserRecord[]>;
  createUser(data: CreateUserInput): Promise<StoredUser>;
  updateUser(id: string, data: UpdateUserInput): Promise<UserRecord | null>;
}

const defaultAuthRepo: AuthRepo = {
  async findByIdentifier(identifier: string): Promise<StoredUser | null> {
    const { db } = await import("../prisma/db");
    const emailCandidate = identifier.toLowerCase();
    const row = await db.orm.public.User.select(
      "id",
      "email",
      "username",
      "passwordHash",
      "name",
      "lastname",
      "role",
      "isActive",
    )
      .where((u) => or(u.username.eq(identifier), u.email.eq(emailCandidate)))
      .first();

    return row ?? null;
  },

  async findById(id: string): Promise<UserRecord | null> {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.User.select(
      "id",
      "email",
      "username",
      "name",
      "lastname",
      "role",
      "isActive",
    )
      .where({ id })
      .first();

    return row ?? null;
  },

  async findStoredById(id: string): Promise<StoredUser | null> {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.User.select(
      "id",
      "email",
      "username",
      "passwordHash",
      "name",
      "lastname",
      "role",
      "isActive",
    )
      .where({ id })
      .first();

    return row ?? null;
  },

  async findConflict(email: string, username: string): Promise<boolean> {
    const { db } = await import("../prisma/db");
    const normalizedEmail = email.toLowerCase();
    const existing = await db.orm.public.User.select("id")
      .where((u) => or(u.email.eq(normalizedEmail), u.username.eq(username)))
      .first();

    return existing !== null;
  },

  async findConflictExcluding(
    email: string,
    username: string,
    excludeUserId: string,
  ): Promise<boolean> {
    const { db } = await import("../prisma/db");
    const normalizedEmail = email.toLowerCase();
    const existing = await db.orm.public.User.select("id")
      .where((u) =>
        and(
          u.id.neq(excludeUserId),
          or(u.email.eq(normalizedEmail), u.username.eq(username)),
        ),
      )
      .first();

    return existing !== null;
  },

  async listUsers(): Promise<UserRecord[]> {
    const { db } = await import("../prisma/db");
    return db.orm.public.User.select(
      "id",
      "email",
      "username",
      "name",
      "lastname",
      "role",
      "isActive",
    )
      .orderBy((u) => u.createdAt.desc())
      .all();
  },

  async createUser(data: CreateUserInput): Promise<StoredUser> {
    const { db } = await import("../prisma/db");
    const created = await db.orm.public.User.create({
      email: data.email.toLowerCase(),
      username: data.username,
      passwordHash: data.passwordHash,
      name: data.name ?? null,
      lastname: data.lastname ?? null,
      role: data.role,
    });

    return {
      id: created.id,
      email: created.email,
      username: created.username,
      passwordHash: created.passwordHash,
      name: created.name,
      lastname: created.lastname,
      role: created.role,
      isActive: created.isActive,
    };
  },

  async updateUser(id: string, data: UpdateUserInput): Promise<UserRecord | null> {
    const { db } = await import("../prisma/db");
    const updated = await db.orm.public.User.where({ id }).update({
      ...(data.email !== undefined ? { email: data.email.toLowerCase() } : {}),
      ...(data.username !== undefined ? { username: data.username } : {}),
      ...(data.name !== undefined ? { name: data.name } : {}),
      ...(data.lastname !== undefined ? { lastname: data.lastname } : {}),
      ...(data.passwordHash !== undefined ? { passwordHash: data.passwordHash } : {}),
      ...(data.role !== undefined ? { role: data.role } : {}),
      ...(data.isActive !== undefined ? { isActive: data.isActive } : {}),
    });
    if (!updated) return null;

    return {
      id: updated.id,
      email: updated.email,
      username: updated.username,
      name: updated.name,
      lastname: updated.lastname,
      role: updated.role,
      isActive: updated.isActive,
    };
  },
};

function toPublicUser(user: UserRecord): SessionUser {
  return {
    id: user.id,
    email: user.email,
    username: user.username,
    name: user.name,
    lastname: user.lastname,
    role: user.role,
  };
}

const loginSchema = z.object({
  identifier: z.string().trim().min(1),
  password: z.string().min(1),
});

const createUserSchema = z.object({
  email: z.string().trim().email(),
  username: z.string().trim().min(3).max(50),
  password: z.string().min(8),
  name: z.string().trim().min(1).optional(),
  lastname: z.string().trim().min(1).optional(),
  role: z.enum(["admin", "staff"]).default("staff"),
});

const updateProfileSchema = z
  .object({
    email: z.string().trim().email(),
    username: z.string().trim().min(3).max(50),
    name: z.string().trim().nullable().optional(),
    lastname: z.string().trim().nullable().optional(),
    currentPassword: z.string().min(1).optional(),
    newPassword: z.string().min(8).optional(),
  })
  .refine((data) => !data.newPassword || Boolean(data.currentPassword), {
    message: "Debes ingresar tu contraseña actual para cambiarla",
    path: ["currentPassword"],
  });

const updateAdminUserSchema = z.object({
  email: z.string().trim().email().optional(),
  username: z.string().trim().min(3).max(50).optional(),
  name: z.string().trim().nullable().optional(),
  lastname: z.string().trim().nullable().optional(),
  role: z.enum(["admin", "staff"]).optional(),
  isActive: z.boolean().optional(),
  password: z.string().min(8).optional(),
});

function toManagedUser(user: UserRecord) {
  return {
    ...toPublicUser(user),
    isActive: user.isActive,
  };
}

export function createAuthRoutes(deps?: {
  repo?: AuthRepo;
  jwtSecret?: string;
}) {
  const repo = deps?.repo ?? defaultAuthRepo;
  const requireAuth = createRequireAuthMiddleware({
    secret: deps?.jwtSecret,
    findUserById: (id) => repo.findById(id),
  });

  const router = new Hono<{ Variables: AuthVariables }>();

  router.post("/login", zValidator("json", loginSchema), async (c) => {
    const { identifier, password } = c.req.valid("json");
    const user = await repo.findByIdentifier(identifier);

    if (!user || !user.isActive) {
      return c.json({ error: "Credenciales inválidas" }, 401);
    }

    const valid = await verifyPassword(password, user.passwordHash);
    if (!valid) {
      return c.json({ error: "Credenciales inválidas" }, 401);
    }

    const token = await signAuthToken(
      {
        id: user.id,
        username: user.username,
        email: user.email,
        role: user.role,
      },
      { secret: deps?.jwtSecret },
    );

    return c.json({
      token,
      user: toPublicUser(user),
    });
  });

  router.get("/me", requireAuth, (c) => {
    return c.json({ user: c.get("user") });
  });

  router.patch("/me", requireAuth, zValidator("json", updateProfileSchema), async (c) => {
    const sessionUser = c.get("user");
    const body = c.req.valid("json");
    const stored = await repo.findStoredById(sessionUser.id);
    if (!stored) {
      return c.json({ error: "Usuario no encontrado" }, 404);
    }

    const normalizedEmail = body.email.toLowerCase();
    const conflict = await repo.findConflictExcluding(
      normalizedEmail,
      body.username,
      sessionUser.id,
    );
    if (conflict) {
      return c.json({ error: "El usuario o correo ya existe" }, 409);
    }

    let passwordHash: string | undefined;
    if (body.newPassword) {
      const valid = await verifyPassword(body.currentPassword ?? "", stored.passwordHash);
      if (!valid) {
        return c.json({ error: "La contraseña actual es incorrecta" }, 400);
      }
      passwordHash = await hashPassword(body.newPassword);
    }

    const cleanName =
      body.name === undefined ? stored.name : body.name?.trim() || null;
    const cleanLastname =
      body.lastname === undefined ? stored.lastname : body.lastname?.trim() || null;

    const updated = await repo.updateUser(sessionUser.id, {
      email: normalizedEmail,
      username: body.username,
      name: cleanName,
      lastname: cleanLastname,
      passwordHash,
    });
    if (!updated) {
      return c.json({ error: "Usuario no encontrado" }, 404);
    }

    return c.json({ user: toPublicUser(updated) });
  });

  router.get("/users", requireAuth, requireAdmin, async (c) => {
    const users = await repo.listUsers();
    return c.json({ users: users.map(toManagedUser) });
  });

  router.post(
    "/users",
    requireAuth,
    requireAdmin,
    zValidator("json", createUserSchema),
    async (c) => {
      const body = c.req.valid("json");
      const normalizedEmail = body.email.toLowerCase();

      const conflict = await repo.findConflict(normalizedEmail, body.username);
      if (conflict) {
        return c.json({ error: "El usuario o correo ya existe" }, 409);
      }

      const passwordHash = await hashPassword(body.password);
      const created = await repo.createUser({
        email: normalizedEmail,
        username: body.username,
        passwordHash,
        name: body.name ?? null,
        lastname: body.lastname ?? null,
        role: body.role,
      });

      return c.json({ user: toManagedUser(created) }, 201);
    },
  );

  router.patch(
    "/users/:id",
    requireAuth,
    requireAdmin,
    zValidator("json", updateAdminUserSchema),
    async (c) => {
      const idParsed = uuidParamSchema.safeParse({ id: c.req.param("id") });
      if (!idParsed.success) {
        return c.json({ error: "ID de usuario inválido" }, 400);
      }
      const targetId = idParsed.data.id;
      const sessionUser = c.get("user");
      const body = c.req.valid("json");

      const existing = await repo.findById(targetId);
      if (!existing) {
        return c.json({ error: "Usuario no encontrado" }, 404);
      }

      if (targetId === sessionUser.id) {
        if (body.isActive === false) {
          return c.json({ error: "No puedes desactivar tu propia cuenta" }, 400);
        }
        if (body.role === "staff") {
          return c.json({ error: "No puedes quitarte el rol de administrador" }, 400);
        }
      }

      const nextEmail = (body.email ?? existing.email).toLowerCase();
      const nextUsername = body.username ?? existing.username;
      const conflict = await repo.findConflictExcluding(nextEmail, nextUsername, targetId);
      if (conflict) {
        return c.json({ error: "El usuario o correo ya existe" }, 409);
      }

      const passwordHash = body.password ? await hashPassword(body.password) : undefined;
      const cleanName =
        body.name === undefined ? undefined : body.name?.trim() || null;
      const cleanLastname =
        body.lastname === undefined ? undefined : body.lastname?.trim() || null;

      const updated = await repo.updateUser(targetId, {
        email: body.email !== undefined ? nextEmail : undefined,
        username: body.username,
        name: cleanName,
        lastname: cleanLastname,
        role: body.role,
        isActive: body.isActive,
        passwordHash,
      });
      if (!updated) {
        return c.json({ error: "Usuario no encontrado" }, 404);
      }

      return c.json({ user: toManagedUser(updated) });
    },
  );

  return router;
}

export const authRoutes = createAuthRoutes();
