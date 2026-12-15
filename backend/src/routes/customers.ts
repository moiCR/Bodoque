import { zValidator } from "@hono/zod-validator";
import { or } from "@prisma/orm-postgres/orm-client";
import { Hono, type MiddlewareHandler } from "hono";
import { z } from "zod";
import {
  escapeLike,
  latitudeSchema,
  listQuerySchema,
  longitudeSchema,
  moneySchema,
  uuidParamSchema,
} from "../lib/validation";
import { requireAuth, type AuthVariables } from "../middleware/session";
import { createCustomerBillingRoutes } from "./customer-billing";

export interface CustomerRecord {
  id: string;
  name: string;
  phone: string | null;
  email: string | null;
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  defaultShipping: string;
  notes: string | null;
  isActive: boolean;
  productsCount: number;
  totalPaid: string;
  totalOwed: string;
  createdAt: Date;
  updatedAt: Date;
}

export interface InvoiceStatsInput {
  total: string | number;
  items?: number | Array<{ quantity: number }> | null;
  payments?: string | number | Array<{ amount: string | number }> | null;
}

function toCents(val: string | number | null | undefined): number {
  if (val == null) return 0;
  const num = typeof val === "number" ? val : Number(val);
  if (!Number.isFinite(num)) return 0;
  return Math.round(num * 100);
}

export interface UninvoicedPurchaseStatsInput {
  quantity: number;
  lineTotal: string | number;
  paidAmount: string | number;
}

export function computeCustomerStats(
  invoices: InvoiceStatsInput[],
  uninvoicedPurchases: number | UninvoicedPurchaseStatsInput[] = [],
): {
  productsCount: number;
  totalPaid: string;
  totalOwed: string;
} {
  let productsCount = typeof uninvoicedPurchases === "number" ? uninvoicedPurchases : 0;
  let totalBilledCents = 0;
  let totalPaidCents = 0;

  if (Array.isArray(uninvoicedPurchases)) {
    for (const purchase of uninvoicedPurchases) {
      productsCount += purchase.quantity;
      const lineCents = Math.max(0, toCents(purchase.lineTotal));
      const paidCents = Math.min(lineCents, Math.max(0, toCents(purchase.paidAmount)));
      totalBilledCents += lineCents;
      totalPaidCents += paidCents;
    }
  }

  for (const inv of invoices) {
    totalBilledCents += toCents(inv.total);

    if (typeof inv.items === "number") {
      productsCount += inv.items;
    } else if (Array.isArray(inv.items)) {
      for (const item of inv.items) {
        productsCount += item.quantity;
      }
    }

    if (Array.isArray(inv.payments)) {
      for (const payment of inv.payments) {
        totalPaidCents += toCents(payment.amount);
      }
    } else if (inv.payments != null) {
      totalPaidCents += toCents(inv.payments);
    }
  }

  const totalOwedCents = Math.max(0, totalBilledCents - totalPaidCents);
  return {
    productsCount,
    totalPaid: (totalPaidCents / 100).toFixed(2),
    totalOwed: (totalOwedCents / 100).toFixed(2),
  };
}

export interface CreateCustomerInput {
  name: string;
  phone: string | null;
  email: string | null;
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  defaultShipping: string;
  notes: string | null;
}

export interface UpdateCustomerInput {
  name?: string;
  phone?: string | null;
  email?: string | null;
  address?: string | null;
  latitude?: number | null;
  longitude?: number | null;
  defaultShipping?: string;
  notes?: string | null;
  isActive?: boolean;
}

export interface CustomerRepo {
  list(params: {
    q?: string;
    includeInactive: boolean;
    limit: number;
    offset: number;
  }): Promise<CustomerRecord[]>;
  findById(id: string): Promise<CustomerRecord | null>;
  create(data: CreateCustomerInput): Promise<CustomerRecord>;
  update(id: string, data: UpdateCustomerInput): Promise<CustomerRecord | null>;
}

const defaultCustomerRepo: CustomerRepo = {
  async list({ q, includeInactive, limit, offset }) {
    const { db } = await import("../prisma/db");
    const base = includeInactive
      ? db.orm.public.Customer
      : db.orm.public.Customer.where({ isActive: true });

    const filtered = q
      ? base.where((c) => {
          const pattern = `%${escapeLike(q)}%`;
          return or(
            c.name.ilike(pattern),
            c.phone.ilike(pattern),
            c.address.ilike(pattern),
          );
        })
      : base;

    const rows = await filtered
      .include("invoices", (inv) =>
        inv
          .select("id", "total")
          .where((i) => i.status.neq("cancelled"))
          .include("items", (items) => items.sum("quantity"))
          .include("payments", (payments) => payments.sum("amount")),
      )
      .include("purchases", (p) =>
        p
          .select("quantity", "lineTotal", "paidAmount")
          .where((item) => item.invoiceId.isNull()),
      )
      .orderBy((c) => c.name.asc())
      .limit(limit)
      .offset(offset)
      .all();

    return rows.map(({ invoices, purchases, ...rest }) => ({
      ...rest,
      ...computeCustomerStats(invoices, purchases),
    }));
  },

  async findById(id) {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.Customer.where({ id })
      .include("invoices", (inv) =>
        inv
          .select("id", "total")
          .where((i) => i.status.neq("cancelled"))
          .include("items", (items) => items.sum("quantity"))
          .include("payments", (payments) => payments.sum("amount")),
      )
      .include("purchases", (p) =>
        p
          .select("quantity", "lineTotal", "paidAmount")
          .where((item) => item.invoiceId.isNull()),
      )
      .first();

    if (!row) return null;
    const { invoices, purchases, ...rest } = row;
    return {
      ...rest,
      ...computeCustomerStats(invoices, purchases),
    };
  },

  async create(data) {
    const { db } = await import("../prisma/db");
    const created = await db.orm.public.Customer.create(data);
    return {
      ...created,
      productsCount: 0,
      totalPaid: "0.00",
      totalOwed: "0.00",
    };
  },

  async update(id, data) {
    const { db } = await import("../prisma/db");
    const updated = await db.orm.public.Customer.where({ id }).update(data);
    if (!updated) return null;
    return this.findById(id);
  },
};

const createCustomerSchema = z
  .object({
    name: z.string().trim().min(1),
    phone: z.string().trim().min(1).nullable().optional(),
    email: z.string().trim().email().nullable().optional(),
    address: z.string().trim().min(1).nullable().optional(),
    latitude: latitudeSchema.nullable().optional(),
    longitude: longitudeSchema.nullable().optional(),
    defaultShipping: moneySchema.default("1500.00"),
    notes: z.string().trim().min(1).nullable().optional(),
  })
  .refine((d) => (d.latitude == null) === (d.longitude == null), {
    message: "Debes enviar tanto latitude como longitude",
  });

const updateCustomerSchema = z
  .object({
    name: z.string().trim().min(1).optional(),
    phone: z.string().trim().min(1).nullable().optional(),
    email: z.string().trim().email().nullable().optional(),
    address: z.string().trim().min(1).nullable().optional(),
    latitude: latitudeSchema.nullable().optional(),
    longitude: longitudeSchema.nullable().optional(),
    defaultShipping: moneySchema.optional(),
    notes: z.string().trim().min(1).nullable().optional(),
    isActive: z.boolean().optional(),
  })
  .refine(
    (d) => {
      const hasLat = d.latitude !== undefined;
      const hasLng = d.longitude !== undefined;
      if (!hasLat && !hasLng) return true;
      if (hasLat !== hasLng) return false;
      return (d.latitude === null) === (d.longitude === null);
    },
    {
      message:
        "Para actualizar coordenadas debes enviar tanto latitude como longitude (ambas numéricas o ambas null)",
    },
  );

const updateLocationSchema = z
  .object({
    latitude: latitudeSchema.nullable(),
    longitude: longitudeSchema.nullable(),
    address: z.string().trim().nullable().optional(),
  })
  .refine((d) => (d.latitude === null) === (d.longitude === null), {
    message: "Debes enviar tanto latitude como longitude (ambas numéricas o ambas null)",
  });

export function createCustomerRoutes(deps?: {
  repo?: CustomerRepo;
  requireAuth?: MiddlewareHandler<{ Variables: AuthVariables }>;
}) {
  const repo = deps?.repo ?? defaultCustomerRepo;
  const authMiddleware = deps?.requireAuth ?? requireAuth;

  const router = new Hono<{ Variables: AuthVariables }>();
  router.use("*", authMiddleware);

  router.get("/", zValidator("query", listQuerySchema), async (c) => {
    const query = c.req.valid("query");
    const customers = await repo.list(query);
    return c.json({ customers });
  });

  router.get("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const customer = await repo.findById(id);
    if (!customer) {
      return c.json({ error: "Cliente no encontrado" }, 404);
    }
    return c.json({ customer });
  });

  router.post("/", zValidator("json", createCustomerSchema), async (c) => {
    const body = c.req.valid("json");
    const customer = await repo.create({
      name: body.name,
      phone: body.phone ?? null,
      email: body.email ? body.email.toLowerCase() : null,
      address: body.address ?? null,
      latitude: body.latitude ?? null,
      longitude: body.longitude ?? null,
      defaultShipping: body.defaultShipping,
      notes: body.notes ?? null,
    });
    return c.json({ customer }, 201);
  });

  router.patch(
    "/:id",
    zValidator("param", uuidParamSchema),
    zValidator("json", updateCustomerSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const body = c.req.valid("json");

      const data: UpdateCustomerInput = {
        ...(body.name !== undefined && { name: body.name }),
        ...(body.phone !== undefined && { phone: body.phone }),
        ...(body.email !== undefined && {
          email: body.email ? body.email.toLowerCase() : null,
        }),
        ...(body.address !== undefined && { address: body.address }),
        ...(body.latitude !== undefined && { latitude: body.latitude }),
        ...(body.longitude !== undefined && { longitude: body.longitude }),
        ...(body.defaultShipping !== undefined && {
          defaultShipping: body.defaultShipping,
        }),
        ...(body.notes !== undefined && { notes: body.notes }),
        ...(body.isActive !== undefined && { isActive: body.isActive }),
      };

      const customer = await repo.update(id, data);
      if (!customer) {
        return c.json({ error: "Cliente no encontrado" }, 404);
      }
      return c.json({ customer });
    },
  );

  router.patch(
    "/:id/location",
    zValidator("param", uuidParamSchema),
    zValidator("json", updateLocationSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const body = c.req.valid("json");

      const data: UpdateCustomerInput = {
        latitude: body.latitude,
        longitude: body.longitude,
        ...(body.address !== undefined && {
          address: body.address && body.address.length > 0 ? body.address : null,
        }),
      };

      const customer = await repo.update(id, data);
      if (!customer) {
        return c.json({ error: "Cliente no encontrado" }, 404);
      }
      return c.json({ customer });
    },
  );

  router.delete("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const customer = await repo.update(id, { isActive: false });
    if (!customer) {
      return c.json({ error: "Cliente no encontrado" }, 404);
    }
    return c.json({ customer });
  });

  router.route("/", createCustomerBillingRoutes({ requireAuth: authMiddleware }));

  return router;
}

export const customerRoutes = createCustomerRoutes();
