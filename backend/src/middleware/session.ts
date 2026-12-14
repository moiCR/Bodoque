import type { MiddlewareHandler } from "hono";
import { verifyAuthToken, type AuthUserRole } from "../lib/jwt";

export interface SessionUser {
  id: string;
  email: string;
  username: string;
  name: string | null;
  lastname: string | null;
  role: AuthUserRole;
}

export interface UserRecord extends SessionUser {
  isActive: boolean;
}

export type AuthVariables = {
  user: SessionUser;
};

export type UserLookupFn = (id: string) => Promise<UserRecord | null>;

async function defaultFindUserById(id: string): Promise<UserRecord | null> {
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

  if (!row) {
    return null;
  }

  return {
    id: row.id,
    email: row.email,
    username: row.username,
    name: row.name,
    lastname: row.lastname,
    role: row.role,
    isActive: row.isActive,
  };
}

function extractBearerToken(header: string | undefined): string | null {
  if (!header) {
    return null;
  }
  const spaceIdx = header.indexOf(" ");
  if (spaceIdx <= 0) {
    return null;
  }
  const scheme = header.slice(0, spaceIdx);
  if (scheme.toLowerCase() !== "bearer") {
    return null;
  }
  const token = header.slice(spaceIdx + 1).trim();
  return token.length > 0 ? token : null;
}

export function createRequireAuthMiddleware(options?: {
  secret?: string;
  findUserById?: UserLookupFn;
}): MiddlewareHandler<{ Variables: AuthVariables }> {
  const findUserById = options?.findUserById ?? defaultFindUserById;

  return async (c, next) => {
    const token = extractBearerToken(c.req.header("authorization"));
    if (!token) {
      return c.json({ error: "Unauthorized" }, 401);
    }

    const payload = await verifyAuthToken(token, options?.secret);
    if (!payload) {
      return c.json({ error: "Unauthorized" }, 401);
    }

    const user = await findUserById(payload.sub);
    if (!user || !user.isActive) {
      return c.json({ error: "Unauthorized" }, 401);
    }

    c.set("user", {
      id: user.id,
      email: user.email,
      username: user.username,
      name: user.name,
      lastname: user.lastname,
      role: user.role,
    });

    await next();
  };
}

export const requireAuth = createRequireAuthMiddleware();

export const requireAdmin: MiddlewareHandler<{
  Variables: AuthVariables;
}> = async (c, next) => {
  const user = c.get("user");
  if (!user || user.role !== "admin") {
    return c.json({ error: "Forbidden" }, 403);
  }
  await next();
};
