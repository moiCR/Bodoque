import { zValidator } from "@hono/zod-validator";
import { or } from "@prisma/orm-postgres/orm-client";
import { Hono } from "hono";
import { z } from "zod";
import { signAuthToken, type AuthUserRole } from "../lib/jwt";
import { hashPassword, verifyPassword } from "../lib/password";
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

export interface AuthRepo {
  findByIdentifier(identifier: string): Promise<StoredUser | null>;
  findById(id: string): Promise<UserRecord | null>;
  findConflict(email: string, username: string): Promise<boolean>;
  createUser(data: CreateUserInput): Promise<StoredUser>;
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

  async findConflict(email: string, username: string): Promise<boolean> {
    const { db } = await import("../prisma/db");
    const normalizedEmail = email.toLowerCase();
    const existing = await db.orm.public.User.select("id")
      .where((u) => or(u.email.eq(normalizedEmail), u.username.eq(username)))
      .first();

    return existing !== null;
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

      return c.json({ user: toPublicUser(created) }, 201);
    },
  );

  return router;
}

export const authRoutes = createAuthRoutes();
