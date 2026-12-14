import { describe, expect, test } from "bun:test";
import { Hono } from "hono";
import {
  buildCanonicalPayload,
  createAppAuthMiddleware,
  NONCE_HEADER,
  SIGNATURE_HEADER,
  TIMESTAMP_HEADER,
} from "./auth";

const TEST_SECRET = "test-secret-key-at-least-32-bytes-long";
const encoder = new TextEncoder();

async function signForTest(
  secret: string,
  method: string,
  pathAndQuery: string,
  timestamp: string,
  nonce: string,
  body = "",
): Promise<string> {
  const bodyDigest = await crypto.subtle.digest("SHA-256", encoder.encode(body));
  const bodyHash = Array.from(new Uint8Array(bodyDigest))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
  const canonical = buildCanonicalPayload(
    method,
    pathAndQuery,
    timestamp,
    nonce,
    bodyHash,
  );
  const key = await crypto.subtle.importKey(
    "raw",
    encoder.encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const sig = await crypto.subtle.sign("HMAC", key, encoder.encode(canonical));
  return Array.from(new Uint8Array(sig))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

function makeTestApp() {
  const app = new Hono();
  app.use("*", createAppAuthMiddleware({ secret: TEST_SECRET }));
  app.get("/ping", (c) => c.text("pong"));
  app.post("/echo", async (c) => {
    const json = await c.req.json();
    return c.json({ received: json });
  });
  return app;
}

describe("appAuthMiddleware", () => {
  test("rejects unsigned requests with 404", async () => {
    const app = makeTestApp();
    const res = await app.request("/ping");
    expect(res.status).toBe(404);
  });

  test("accepts valid signed GET request", async () => {
    const app = makeTestApp();
    const ts = Math.floor(Date.now() / 1000).toString();
    const nonce = crypto.randomUUID();
    const sig = await signForTest(TEST_SECRET, "GET", "/ping", ts, nonce);

    const res = await app.request("/ping", {
      headers: {
        [TIMESTAMP_HEADER]: ts,
        [NONCE_HEADER]: nonce,
        [SIGNATURE_HEADER]: sig,
      },
    });
    expect(res.status).toBe(200);
    expect(await res.text()).toBe("pong");
  });

  test("accepts valid signed POST JSON and preserves request body", async () => {
    const app = makeTestApp();
    const ts = Math.floor(Date.now() / 1000).toString();
    const nonce = crypto.randomUUID();
    const body = JSON.stringify({ hello: "world" });
    const sig = await signForTest(
      TEST_SECRET,
      "POST",
      "/echo?x=1",
      ts,
      nonce,
      body,
    );

    const res = await app.request("/echo?x=1", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        [TIMESTAMP_HEADER]: ts,
        [NONCE_HEADER]: nonce,
        [SIGNATURE_HEADER]: sig,
      },
      body,
    });
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual({ received: { hello: "world" } });
  });

  test("rejects replayed nonce with 404", async () => {
    const app = makeTestApp();
    const ts = Math.floor(Date.now() / 1000).toString();
    const nonce = crypto.randomUUID();
    const sig = await signForTest(TEST_SECRET, "GET", "/ping", ts, nonce);
    const headers = {
      [TIMESTAMP_HEADER]: ts,
      [NONCE_HEADER]: nonce,
      [SIGNATURE_HEADER]: sig,
    };

    const first = await app.request("/ping", { headers });
    expect(first.status).toBe(200);

    const replay = await app.request("/ping", { headers });
    expect(replay.status).toBe(404);
  });

  test("rejects expired timestamp with 404", async () => {
    const app = makeTestApp();
    const oldTs = (Math.floor(Date.now() / 1000) - 120).toString();
    const nonce = crypto.randomUUID();
    const sig = await signForTest(TEST_SECRET, "GET", "/ping", oldTs, nonce);

    const res = await app.request("/ping", {
      headers: {
        [TIMESTAMP_HEADER]: oldTs,
        [NONCE_HEADER]: nonce,
        [SIGNATURE_HEADER]: sig,
      },
    });
    expect(res.status).toBe(404);
  });

  test("rejects tampered body with 404", async () => {
    const app = makeTestApp();
    const ts = Math.floor(Date.now() / 1000).toString();
    const nonce = crypto.randomUUID();
    const sig = await signForTest(
      TEST_SECRET,
      "POST",
      "/echo",
      ts,
      nonce,
      JSON.stringify({ role: "user" }),
    );

    const res = await app.request("/echo", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        [TIMESTAMP_HEADER]: ts,
        [NONCE_HEADER]: nonce,
        [SIGNATURE_HEADER]: sig,
      },
      body: JSON.stringify({ role: "admin" }),
    });
    expect(res.status).toBe(404);
  });

  test("rejects tampered query string with 404", async () => {
    const app = makeTestApp();
    const ts = Math.floor(Date.now() / 1000).toString();
    const nonce = crypto.randomUUID();
    const sig = await signForTest(TEST_SECRET, "GET", "/ping?a=1", ts, nonce);

    const res = await app.request("/ping?a=2", {
      headers: {
        [TIMESTAMP_HEADER]: ts,
        [NONCE_HEADER]: nonce,
        [SIGNATURE_HEADER]: sig,
      },
    });
    expect(res.status).toBe(404);
  });

  test("matches cross-language test vector with Rust client", async () => {
    const sig = await signForTest(
      TEST_SECRET,
      "POST",
      "/contracts?status=active",
      "1765683600",
      "550e8400-e29b-41d4-a716-446655440000",
      '{"hello":"world"}',
    );
    expect(sig).toBe(
      "ffafa5de60ed134a2a04d53ae9bb9d0427b115d9bc9a4de1efd5b435cf9d11e1",
    );
  });
});
