import { describe, expect, test } from "bun:test";
import { signAuthToken, verifyAuthToken } from "../lib/jwt";
import { hashPassword, verifyPassword } from "../lib/password";
import {
  createAuthRoutes,
  type AuthRepo,
  type CreateUserInput,
  type StoredUser,
} from "./auth";

const TEST_JWT_SECRET = "test-jwt-secret-at-least-32-bytes-long";

function createInMemoryAuthRepo(initialUsers: StoredUser[] = []): AuthRepo {
  const users = [...initialUsers];
  let seq = 1;

  return {
    async findByIdentifier(identifier: string) {
      const lower = identifier.toLowerCase();
      return (
        users.find(
          (u) => u.username === identifier || u.email.toLowerCase() === lower,
        ) ?? null
      );
    },
    async findById(id: string) {
      return users.find((u) => u.id === id) ?? null;
    },
    async findConflict(email: string, username: string) {
      const lower = email.toLowerCase();
      return users.some(
        (u) => u.email.toLowerCase() === lower || u.username === username,
      );
    },
    async createUser(data: CreateUserInput) {
      const created: StoredUser = {
        id: `01940000-0000-7000-8000-00000000000${seq++}`,
        email: data.email.toLowerCase(),
        username: data.username,
        passwordHash: data.passwordHash,
        name: data.name ?? null,
        lastname: data.lastname ?? null,
        role: data.role,
        isActive: true,
      };
      users.push(created);
      return created;
    },
  };
}

describe("password helper", () => {
  test("hashes and verifies matching password", async () => {
    const hash = await hashPassword("super-secret-123");
    expect(hash.startsWith("scrypt$")).toBe(true);
    expect(await verifyPassword("super-secret-123", hash)).toBe(true);
  });

  test("rejects wrong password and malformed hashes", async () => {
    const hash = await hashPassword("super-secret-123");
    expect(await verifyPassword("wrong-password", hash)).toBe(false);
    expect(await verifyPassword("super-secret-123", "plain:hash")).toBe(false);
    expect(await verifyPassword("super-secret-123", "scrypt$zz$zz")).toBe(false);
  });
});

describe("jwt helper", () => {
  test("signs and verifies token payload", async () => {
    const token = await signAuthToken(
      {
        id: "user-1",
        username: "moi",
        email: "moi@example.com",
        role: "admin",
      },
      { secret: TEST_JWT_SECRET },
    );

    const payload = await verifyAuthToken(token, TEST_JWT_SECRET);
    expect(payload).not.toBeNull();
    expect(payload?.sub).toBe("user-1");
    expect(payload?.username).toBe("moi");
    expect(payload?.role).toBe("admin");
  });

  test("rejects tampered token and wrong secret", async () => {
    const token = await signAuthToken(
      {
        id: "user-1",
        username: "moi",
        email: "moi@example.com",
        role: "admin",
      },
      { secret: TEST_JWT_SECRET },
    );

    const tampered = `${token.slice(0, -4)}xxxx`;
    expect(await verifyAuthToken(tampered, TEST_JWT_SECRET)).toBeNull();
    expect(await verifyAuthToken(token, "different-secret-key")).toBeNull();
  });
});

describe("auth routes", () => {
  test("POST /login succeeds with username or email and omits passwordHash", async () => {
    const passwordHash = await hashPassword("clave-segura-99");
    const repo = createInMemoryAuthRepo([
      {
        id: "u-admin",
        email: "admin@bodoque.com",
        username: "admin",
        passwordHash,
        name: "Moi",
        lastname: "CR",
        role: "admin",
        isActive: true,
      },
    ]);
    const app = createAuthRoutes({ repo, jwtSecret: TEST_JWT_SECRET });

    const byUsername = await app.request("/login", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ identifier: "admin", password: "clave-segura-99" }),
    });
    expect(byUsername.status).toBe(200);
    const json1 = (await byUsername.json()) as {
      token: string;
      user: Record<string, unknown>;
    };
    expect(typeof json1.token).toBe("string");
    expect(json1.user).toEqual({
      id: "u-admin",
      email: "admin@bodoque.com",
      username: "admin",
      name: "Moi",
      lastname: "CR",
      role: "admin",
    });
    expect("passwordHash" in json1.user).toBe(false);

    const byEmail = await app.request("/login", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        identifier: "ADMIN@BODOQUE.COM",
        password: "clave-segura-99",
      }),
    });
    expect(byEmail.status).toBe(200);
  });

  test("POST /login rejects wrong password and inactive users with 401", async () => {
    const passwordHash = await hashPassword("clave-segura-99");
    const repo = createInMemoryAuthRepo([
      {
        id: "u-1",
        email: "active@bodoque.com",
        username: "active",
        passwordHash,
        name: null,
        lastname: null,
        role: "staff",
        isActive: true,
      },
      {
        id: "u-2",
        email: "inactive@bodoque.com",
        username: "inactive",
        passwordHash,
        name: null,
        lastname: null,
        role: "staff",
        isActive: false,
      },
    ]);
    const app = createAuthRoutes({ repo, jwtSecret: TEST_JWT_SECRET });

    const wrongPass = await app.request("/login", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ identifier: "active", password: "nope" }),
    });
    expect(wrongPass.status).toBe(401);

    const inactive = await app.request("/login", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        identifier: "inactive",
        password: "clave-segura-99",
      }),
    });
    expect(inactive.status).toBe(401);
  });

  test("GET /me returns session user and rejects missing/deactivated users", async () => {
    const passwordHash = await hashPassword("clave-segura-99");
    const storedUser: StoredUser = {
      id: "u-1",
      email: "staff@bodoque.com",
      username: "staff1",
      passwordHash,
      name: "Ana",
      lastname: null,
      role: "staff",
      isActive: true,
    };
    const repo = createInMemoryAuthRepo([storedUser]);
    const app = createAuthRoutes({ repo, jwtSecret: TEST_JWT_SECRET });

    const noAuth = await app.request("/me");
    expect(noAuth.status).toBe(401);

    const loginRes = await app.request("/login", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ identifier: "staff1", password: "clave-segura-99" }),
    });
    const { token } = (await loginRes.json()) as { token: string };

    const meRes = await app.request("/me", {
      headers: { authorization: `Bearer ${token}` },
    });
    expect(meRes.status).toBe(200);
    expect(await meRes.json()).toEqual({
      user: {
        id: "u-1",
        email: "staff@bodoque.com",
        username: "staff1",
        name: "Ana",
        lastname: null,
        role: "staff",
      },
    });

    storedUser.isActive = false;
    const afterDeactivation = await app.request("/me", {
      headers: { authorization: `Bearer ${token}` },
    });
    expect(afterDeactivation.status).toBe(401);
  });

  test("POST /users allows admin, rejects duplicates with 409, rejects staff with 403", async () => {
    const passwordHash = await hashPassword("clave-segura-99");
    const repo = createInMemoryAuthRepo([
      {
        id: "u-admin",
        email: "admin@bodoque.com",
        username: "admin",
        passwordHash,
        name: "Admin",
        lastname: null,
        role: "admin",
        isActive: true,
      },
      {
        id: "u-staff",
        email: "staff@bodoque.com",
        username: "staff",
        passwordHash,
        name: "Staff",
        lastname: null,
        role: "staff",
        isActive: true,
      },
    ]);
    const app = createAuthRoutes({ repo, jwtSecret: TEST_JWT_SECRET });

    const adminToken = await signAuthToken(
      {
        id: "u-admin",
        username: "admin",
        email: "admin@bodoque.com",
        role: "admin",
      },
      { secret: TEST_JWT_SECRET },
    );
    const staffToken = await signAuthToken(
      {
        id: "u-staff",
        username: "staff",
        email: "staff@bodoque.com",
        role: "staff",
      },
      { secret: TEST_JWT_SECRET },
    );

    const createRes = await app.request("/users", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        authorization: `Bearer ${adminToken}`,
      },
      body: JSON.stringify({
        email: "ayudante@bodoque.com",
        username: "ayudante",
        password: "password-123",
        name: "Luis",
      }),
    });
    expect(createRes.status).toBe(201);
    const createdJson = (await createRes.json()) as {
      user: { username: string; role: string };
    };
    expect(createdJson.user.username).toBe("ayudante");
    expect(createdJson.user.role).toBe("staff");

    const dupRes = await app.request("/users", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        authorization: `Bearer ${adminToken}`,
      },
      body: JSON.stringify({
        email: "ayudante@bodoque.com",
        username: "otro",
        password: "password-123",
      }),
    });
    expect(dupRes.status).toBe(409);

    const forbiddenRes = await app.request("/users", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        authorization: `Bearer ${staffToken}`,
      },
      body: JSON.stringify({
        email: "nuevo@bodoque.com",
        username: "nuevo",
        password: "password-123",
      }),
    });
    expect(forbiddenRes.status).toBe(403);
  });
});
