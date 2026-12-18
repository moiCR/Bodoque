import type { MiddlewareHandler } from "hono";

export const TIMESTAMP_HEADER = "x-timestamp";
export const NONCE_HEADER = "x-nonce";
export const SIGNATURE_HEADER = "x-signature";

const EMPTY_BODY_SHA256 =
  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

const TIMESTAMP_REGEX = /^\d{10,11}$/;
const NONCE_REGEX = /^[a-zA-Z0-9_-]{16,128}$/;
const HEX_64_REGEX = /^[0-9a-f]{64}$/i;

const DEFAULT_MAX_SKEW_SECONDS = 60;
const MAX_NONCE_CACHE_SIZE = 10_000;

const encoder = new TextEncoder();

export interface AppAuthOptions {
  /** Override secret (defaults to process.env.APP_SECRET). */
  secret?: string;
  /** Maximum allowed clock skew in seconds (default: 60). */
  maxSkewSeconds?: number;
}

function bytesToHex(bytes: Uint8Array): string {
  let hex = "";
  for (let i = 0; i < bytes.length; i++) {
    hex += bytes[i]!.toString(16).padStart(2, "0");
  }
  return hex;
}

function hexToBytes(hex: string): Uint8Array<ArrayBuffer> | null {
  if (!HEX_64_REGEX.test(hex)) {
    return null;
  }
  const bytes = new Uint8Array(32);
  for (let i = 0; i < 32; i++) {
    bytes[i] = Number.parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  }
  return bytes;
}

async function sha256Hex(buffer: ArrayBuffer): Promise<string> {
  if (buffer.byteLength === 0) {
    return EMPTY_BODY_SHA256;
  }
  const digest = await crypto.subtle.digest("SHA-256", buffer);
  return bytesToHex(new Uint8Array(digest));
}

export function buildCanonicalPayload(
  method: string,
  pathAndQuery: string,
  timestamp: string,
  nonce: string,
  bodySha256Hex: string,
): string {
  return `${method.toUpperCase()}\n${pathAndQuery}\n${timestamp}\n${nonce}\n${bodySha256Hex}`;
}

export function createAppAuthMiddleware(
  options: AppAuthOptions = {},
): MiddlewareHandler {
  const maxSkewSeconds = options.maxSkewSeconds ?? DEFAULT_MAX_SKEW_SECONDS;
  const nonceTtlMs = (maxSkewSeconds * 2 + 10) * 1000;

  const usedNonces = new Map<string, number>();
  let cachedSecret: string | undefined;
  let cachedKeyPromise: Promise<CryptoKey> | undefined;
  let warnedMissingSecret = false;

  function getSigningKey(secret: string): Promise<CryptoKey> {
    if (cachedSecret !== secret || !cachedKeyPromise) {
      cachedSecret = secret;
      cachedKeyPromise = crypto.subtle.importKey(
        "raw",
        encoder.encode(secret),
        { name: "HMAC", hash: "SHA-256" },
        false,
        ["verify"],
      );
    }
    return cachedKeyPromise;
  }

  function pruneExpiredNonces(nowMs: number): void {
    for (const [nonce, expiresAt] of usedNonces) {
      if (expiresAt <= nowMs) {
        usedNonces.delete(nonce);
      }
    }
    if (usedNonces.size >= MAX_NONCE_CACHE_SIZE) {
      const toDelete = usedNonces.size - Math.floor(MAX_NONCE_CACHE_SIZE / 2);
      let deleted = 0;
      for (const key of usedNonces.keys()) {
        usedNonces.delete(key);
        deleted++;
        if (deleted >= toDelete) break;
      }
    }
  }

  return async (c, next) => {
    const secret = options.secret ?? process.env.APP_SECRET;
    if (!secret) {
      if (!warnedMissingSecret) {
        warnedMissingSecret = true;
        console.error(
          "[appAuth] APP_SECRET is not configured; rejecting all requests.",
        );
      }
      return c.text("Not Found", 404);
    }

    const timestamp = c.req.header(TIMESTAMP_HEADER);
    const nonce = c.req.header(NONCE_HEADER);
    const signature = c.req.header(SIGNATURE_HEADER);

    if (!timestamp || !nonce || !signature) {
      return c.text("Not Found", 404);
    }

    if (!TIMESTAMP_REGEX.test(timestamp) || !NONCE_REGEX.test(nonce)) {
      return c.text("Not Found", 404);
    }

    const sigBytes = hexToBytes(signature);
    if (!sigBytes) {
      return c.text("Not Found", 404);
    }

    const nowMs = Date.now();
    const nowSec = Math.floor(nowMs / 1000);
    const reqTs = Number(timestamp);
    if (!Number.isFinite(reqTs) || Math.abs(nowSec - reqTs) > maxSkewSeconds) {
      return c.text("Not Found", 404);
    }

    const existingExpiry = usedNonces.get(nonce);
    if (existingExpiry !== undefined && existingExpiry > nowMs) {
      return c.text("Not Found", 404);
    }

    let bodyHash = EMPTY_BODY_SHA256;
    if (c.req.raw.body !== null) {
      const bodyBuffer = await c.req.raw.clone().arrayBuffer();
      bodyHash = await sha256Hex(bodyBuffer);
    }

    const url = new URL(c.req.url);
    const pathAndQuery = url.pathname + url.search;
    const canonical = buildCanonicalPayload(
      c.req.method,
      pathAndQuery,
      timestamp,
      nonce,
      bodyHash,
    );

    const key = await getSigningKey(secret);
    const valid = await crypto.subtle.verify(
      "HMAC",
      key,
      sigBytes,
      encoder.encode(canonical),
    );

    if (!valid) {
      return c.text("Not Found", 404);
    }

    if (usedNonces.size >= MAX_NONCE_CACHE_SIZE) {
      pruneExpiredNonces(nowMs);
    }
    usedNonces.set(nonce, nowMs + nonceTtlMs);

    await next();
  };
}

export const appAuthMiddleware = createAppAuthMiddleware();
