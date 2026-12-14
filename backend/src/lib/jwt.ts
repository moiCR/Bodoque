import { sign, verify } from "hono/jwt";

export type AuthUserRole = "admin" | "staff";

export interface AuthUserPayload {
  sub: string;
  username: string;
  email: string;
  role: AuthUserRole;
  iat: number;
  exp: number;
}

export const DEFAULT_TOKEN_TTL_SECONDS = 7 * 24 * 60 * 60;

function resolveJwtSecret(override?: string): string | undefined {
  const secret = override ?? process.env.JWT_SECRET;
  if (!secret || secret.trim().length === 0) {
    return undefined;
  }
  return secret;
}

export async function signAuthToken(
  user: { id: string; username: string; email: string; role: AuthUserRole },
  options?: { secret?: string; ttlSeconds?: number },
): Promise<string> {
  const secret = resolveJwtSecret(options?.secret);
  if (!secret) {
    throw new Error("JWT_SECRET is not configured");
  }

  const now = Math.floor(Date.now() / 1000);
  const ttl = options?.ttlSeconds ?? DEFAULT_TOKEN_TTL_SECONDS;
  const payload = {
    sub: user.id,
    username: user.username,
    email: user.email,
    role: user.role,
    iat: now,
    exp: now + ttl,
  };

  return sign(payload, secret, "HS256");
}

export async function verifyAuthToken(
  token: string,
  secretOverride?: string,
): Promise<AuthUserPayload | null> {
  const secret = resolveJwtSecret(secretOverride);
  if (!secret || !token) {
    return null;
  }

  try {
    const raw = await verify(token, secret, "HS256");
    if (
      typeof raw.sub !== "string" ||
      raw.sub.length === 0 ||
      typeof raw.username !== "string" ||
      typeof raw.email !== "string" ||
      (raw.role !== "admin" && raw.role !== "staff") ||
      typeof raw.iat !== "number" ||
      typeof raw.exp !== "number"
    ) {
      return null;
    }

    return {
      sub: raw.sub,
      username: raw.username,
      email: raw.email,
      role: raw.role,
      iat: raw.iat,
      exp: raw.exp,
    };
  } catch {
    return null;
  }
}
