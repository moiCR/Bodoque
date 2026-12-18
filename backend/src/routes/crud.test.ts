import { describe, expect, test } from "bun:test";
import type { MiddlewareHandler } from "hono";
import type { AuthVariables } from "../middleware/session";
import {
  computeCustomerStats,
  createCustomerRoutes,
  type CreateCustomerInput,
  type CustomerRecord,
  type CustomerRepo,
  type UpdateCustomerInput,
} from "./customers";
import {
  createPeriodRoutes,
  type BillingPeriodRecord,
  type CreatePeriodInput,
  type PeriodRepo,
  type UpdatePeriodInput,
} from "./periods";
import {
  createProductRoutes,
  type CreateProductInput,
  type ProductRecord,
  type ProductRepo,
  type UpdateProductInput,
} from "./products";

const allowAuth: MiddlewareHandler<{ Variables: AuthVariables }> = async (
  c,
  next,
) => {
  c.set("user", {
    id: "01940000-0000-7000-8000-000000000001",
    email: "admin@bodoque.com",
    username: "admin",
    name: "Admin",
    lastname: null,
    role: "admin",
  });
  await next();
};

const rejectAuth: MiddlewareHandler<{ Variables: AuthVariables }> = async (c) =>
  c.json({ error: "Unauthorized" }, 401);

function makeUuid(seq: number): string {
  return `01940000-0000-7000-8000-${String(seq).padStart(12, "0")}`;
}

function createInMemoryCustomerRepo(): CustomerRepo {
  const rows: CustomerRecord[] = [];
  let seq = 1;

  return {
    async list({ q, includeInactive, limit, offset }) {
      const needle = q?.toLowerCase();
      return rows
        .filter((r) => (includeInactive ? true : r.isActive))
        .filter((r) =>
          needle
            ? r.name.toLowerCase().includes(needle) ||
              (r.phone?.toLowerCase().includes(needle) ?? false) ||
              (r.address?.toLowerCase().includes(needle) ?? false)
            : true,
        )
        .sort((a, b) => a.name.localeCompare(b.name))
        .slice(offset, offset + limit);
    },
    async findById(id) {
      return rows.find((r) => r.id === id) ?? null;
    },
    async create(data: CreateCustomerInput) {
      const now = new Date();
      const record: CustomerRecord = {
        id: makeUuid(seq++),
        ...data,
        isActive: true,
        productsCount: 0,
        totalPaid: "0.00",
        totalOwed: "0.00",
        createdAt: now,
        updatedAt: now,
      };
      rows.push(record);
      return record;
    },
    async update(id: string, data: UpdateCustomerInput) {
      const idx = rows.findIndex((r) => r.id === id);
      if (idx === -1) return null;
      const updated: CustomerRecord = {
        ...rows[idx]!,
        ...data,
        updatedAt: new Date(),
      };
      rows[idx] = updated;
      return updated;
    },
  };
}

function createInMemoryProductRepo(): ProductRepo {
  const rows: ProductRecord[] = [];
  let seq = 1;

  return {
    async list({ q, includeInactive, limit, offset }) {
      const needle = q?.toLowerCase();
      return rows
        .filter((r) => (includeInactive ? true : r.isActive))
        .filter((r) =>
          needle
            ? (r.code?.toLowerCase().includes(needle) ?? false) ||
              r.name.toLowerCase().includes(needle) ||
              (r.color?.toLowerCase().includes(needle) ?? false) ||
              (r.size?.toLowerCase().includes(needle) ?? false) ||
              (r.designRef?.toLowerCase().includes(needle) ?? false)
            : true,
        )
        .sort((a, b) => a.name.localeCompare(b.name))
        .slice(offset, offset + limit);
    },
    async findById(id) {
      return rows.find((r) => r.id === id) ?? null;
    },
    async create(data: CreateProductInput) {
      const now = new Date();
      const record: ProductRecord = {
        id: makeUuid(seq++),
        ...data,
        isActive: true,
        createdAt: now,
        updatedAt: now,
      };
      rows.push(record);
      return record;
    },
    async update(id: string, data: UpdateProductInput) {
      const idx = rows.findIndex((r) => r.id === id);
      if (idx === -1) return null;
      const updated: ProductRecord = {
        ...rows[idx]!,
        ...data,
        updatedAt: new Date(),
      };
      rows[idx] = updated;
      return updated;
    },
  };
}

function createInMemoryPeriodRepo(): PeriodRepo {
  const rows: BillingPeriodRecord[] = [];
  let seq = 1;

  return {
    async list({ q, closed, limit, offset }) {
      const needle = q?.toLowerCase();
      return rows
        .filter((r) => (closed === undefined ? true : r.isClosed === closed))
        .filter((r) => (needle ? r.name.toLowerCase().includes(needle) : true))
        .slice()
        .reverse()
        .slice(offset, offset + limit);
    },
    async findById(id) {
      return rows.find((r) => r.id === id) ?? null;
    },
    async findByName(name) {
      return rows.find((r) => r.name === name) ?? null;
    },
    async create(data: CreatePeriodInput) {
      const now = new Date();
      const record: BillingPeriodRecord = {
        id: makeUuid(seq++),
        ...data,
        createdAt: now,
        updatedAt: now,
      };
      rows.push(record);
      return record;
    },
    async update(id: string, data: UpdatePeriodInput) {
      const idx = rows.findIndex((r) => r.id === id);
      if (idx === -1) return null;
      const updated: BillingPeriodRecord = {
        ...rows[idx]!,
        ...data,
        updatedAt: new Date(),
      };
      rows[idx] = updated;
      return updated;
    },
    async delete(id: string) {
      const idx = rows.findIndex((r) => r.id === id);
      if (idx === -1) return false;
      rows.splice(idx, 1);
      return true;
    },
  };
}

describe("CRUD auth protection", () => {
  test("rejects unauthorized requests across all 3 routers with 401", async () => {
    const customers = createCustomerRoutes({
      repo: createInMemoryCustomerRepo(),
      requireAuth: rejectAuth,
    });
    const products = createProductRoutes({
      repo: createInMemoryProductRepo(),
      requireAuth: rejectAuth,
    });
    const periods = createPeriodRoutes({
      repo: createInMemoryPeriodRepo(),
      requireAuth: rejectAuth,
    });

    expect((await customers.request("/")).status).toBe(401);
    expect((await products.request("/")).status).toBe(401);
    expect((await periods.request("/")).status).toBe(401);
  });
});

describe("customers routes", () => {
  test("creates with and without GPS coords and validates coordinate pairs/ranges", async () => {
    const app = createCustomerRoutes({
      repo: createInMemoryCustomerRepo(),
      requireAuth: allowAuth,
    });

    const c1 = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "LIANETH SEGURA ROMERO",
        defaultShipping: 1500,
      }),
    });
    expect(c1.status).toBe(201);
    const json1 = (await c1.json()) as { customer: CustomerRecord };
    expect(json1.customer.latitude).toBeNull();
    expect(json1.customer.longitude).toBeNull();
    expect(json1.customer.defaultShipping).toBe("1500.00");

    const c2 = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "VANESSA GARITA CORDOBA",
        address: "Cartago centro",
        latitude: 9.8644,
        longitude: -83.9194,
        defaultShipping: "2000",
      }),
    });
    expect(c2.status).toBe(201);
    const json2 = (await c2.json()) as { customer: CustomerRecord };
    expect(json2.customer.latitude).toBe(9.8644);
    expect(json2.customer.longitude).toBe(-83.9194);

    const singleCoord = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "Solo Latitud",
        latitude: 9.9,
      }),
    });
    expect(singleCoord.status).toBe(400);

    const outOfRange = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "Rango malo",
        latitude: 95,
        longitude: -84,
      }),
    });
    expect(outOfRange.status).toBe(400);
  });

  test("searches, updates GPS via PATCH /:id/location, and soft-deletes", async () => {
    const app = createCustomerRoutes({
      repo: createInMemoryCustomerRepo(),
      requireAuth: allowAuth,
    });

    const createRes = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "KATHERINE RAMIREZ CASTILLO",
        phone: "8888-9999",
      }),
    });
    const { customer } = (await createRes.json()) as {
      customer: CustomerRecord;
    };

    const searchRes = await app.request("/?q=katherine");
    expect(searchRes.status).toBe(200);
    const searchJson = (await searchRes.json()) as {
      customers: CustomerRecord[];
    };
    expect(searchJson.customers).toHaveLength(1);

    const locRes = await app.request(`/${customer.id}/location`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        latitude: 9.9281,
        longitude: -84.0907,
        address: "200m norte del parque",
      }),
    });
    expect(locRes.status).toBe(200);
    const locJson = (await locRes.json()) as { customer: CustomerRecord };
    expect(locJson.customer.latitude).toBe(9.9281);
    expect(locJson.customer.address).toBe("200m norte del parque");

    const clearLocRes = await app.request(`/${customer.id}/location`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ latitude: null, longitude: null }),
    });
    expect(clearLocRes.status).toBe(200);
    const cleared = (await clearLocRes.json()) as { customer: CustomerRecord };
    expect(cleared.customer.latitude).toBeNull();
    expect(cleared.customer.longitude).toBeNull();

    const delRes = await app.request(`/${customer.id}`, { method: "DELETE" });
    expect(delRes.status).toBe(200);

    const activeList = (await (await app.request("/")).json()) as {
      customers: CustomerRecord[];
    };
    expect(activeList.customers).toHaveLength(0);

    const allList = (await (
      await app.request("/?includeInactive=true")
    ).json()) as { customers: CustomerRecord[] };
    expect(allList.customers).toHaveLength(1);
    expect(allList.customers[0]?.isActive).toBe(false);
  });
});

describe("products routes", () => {
  test("supports codeless products and duplicate supplier codes, search, update, soft-delete", async () => {
    const app = createProductRoutes({
      repo: createInMemoryProductRepo(),
      requireAuth: allowAuth,
    });

    const codeless = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "COBIJA INDIVIDUAL CARTAGINES",
        defaultPrice: 12500,
      }),
    });
    expect(codeless.status).toBe(201);

    const v1 = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        code: "chm0050",
        name: "CAMISETA POLO CLASICA",
        color: "ARENA",
        size: "L",
        defaultPrice: 4700,
      }),
    });
    expect(v1.status).toBe(201);
    const v1Json = (await v1.json()) as { product: ProductRecord };
    expect(v1Json.product.code).toBe("CHM0050");

    const v2 = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        code: "CHM0050",
        name: "CAMISETA POLO CLASICA",
        color: "CELESTE",
        size: "L",
        defaultPrice: 4700,
      }),
    });
    expect(v2.status).toBe(201);

    const byCode = (await (await app.request("/?q=CHM0050")).json()) as {
      products: ProductRecord[];
    };
    expect(byCode.products).toHaveLength(2);

    const byName = (await (await app.request("/?q=cartagines")).json()) as {
      products: ProductRecord[];
    };
    expect(byName.products).toHaveLength(1);

    const patchRes = await app.request(`/${v1Json.product.id}`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ defaultPrice: 5000 }),
    });
    expect(patchRes.status).toBe(200);
    const patched = (await patchRes.json()) as { product: ProductRecord };
    expect(patched.product.defaultPrice).toBe("5000.00");

    expect(
      (await app.request(`/${v1Json.product.id}`, { method: "DELETE" })).status,
    ).toBe(200);
    const remaining = (await (await app.request("/?q=CHM0050")).json()) as {
      products: ProductRecord[];
    };
    expect(remaining.products).toHaveLength(1);
  });
});

describe("periods routes", () => {
  test("creates, rejects duplicate names with 409, closes, and deletes", async () => {
    const app = createPeriodRoutes({
      repo: createInMemoryPeriodRepo(),
      requireAuth: allowAuth,
    });

    const createdRes = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "1 AL 8 DIC",
        startDate: "2026-12-01",
        endDate: "2026-12-08",
        defaultIssueDate: "2026-12-10",
        defaultDueDate: "2027-01-01",
      }),
    });
    expect(createdRes.status).toBe(201);
    const { period } = (await createdRes.json()) as {
      period: BillingPeriodRecord;
    };

    const dupRes = await app.request("/", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ name: "1 AL 8 DIC" }),
    });
    expect(dupRes.status).toBe(409);

    const closeRes = await app.request(`/${period.id}`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ isClosed: true }),
    });
    expect(closeRes.status).toBe(200);
    const closedJson = (await closeRes.json()) as {
      period: BillingPeriodRecord;
    };
    expect(closedJson.period.isClosed).toBe(true);

    const delRes = await app.request(`/${period.id}`, { method: "DELETE" });
    expect(delRes.status).toBe(200);

    const getAfter = await app.request(`/${period.id}`);
    expect(getAfter.status).toBe(404);
  });

  test("computeCustomerStats sums products, paid, and clamps owed", () => {
    expect(computeCustomerStats([])).toEqual({
      productsCount: 0,
      totalPaid: "0.00",
      totalOwed: "0.00",
    });

    expect(
      computeCustomerStats([
        { total: "10500.00", items: 3, payments: "4000.00" },
        { total: "5000.50", items: 2, payments: null },
      ]),
    ).toEqual({
      productsCount: 5,
      totalPaid: "4000.00",
      totalOwed: "11500.50",
    });

    expect(
      computeCustomerStats([
        { total: "2500.00", items: 1, payments: "3000.00" },
      ]),
    ).toEqual({
      productsCount: 1,
      totalPaid: "3000.00",
      totalOwed: "0.00",
    });

    expect(
      computeCustomerStats(
        [{ total: "5000.00", items: 1, payments: "5000.00" }],
        [{ quantity: 2, lineTotal: "8000.00", paidAmount: "2500.00" }],
      ),
    ).toEqual({
      productsCount: 3,
      totalPaid: "7500.00",
      totalOwed: "5500.00",
    });
  });
});
