import { zValidator } from "@hono/zod-validator";
import { Hono, type MiddlewareHandler } from "hono";
import { z } from "zod";
import { escapeLike, isoDateSchema, uuidParamSchema } from "../lib/validation";
import { requireAuth, type AuthVariables } from "../middleware/session";

export interface BillingPeriodRecord {
  id: string;
  name: string;
  startDate: string | null;
  endDate: string | null;
  defaultIssueDate: string | null;
  defaultDueDate: string | null;
  pdfKey?: string | null;
  isClosed: boolean;
  createdAt: Date;
  updatedAt: Date;
}

export interface CreatePeriodInput {
  name: string;
  startDate: string | null;
  endDate: string | null;
  defaultIssueDate: string | null;
  defaultDueDate: string | null;
  pdfKey?: string | null;
  isClosed: boolean;
}

export interface UpdatePeriodInput {
  name?: string;
  startDate?: string | null;
  endDate?: string | null;
  defaultIssueDate?: string | null;
  defaultDueDate?: string | null;
  isClosed?: boolean;
}

export interface PeriodRepo {
  list(params: {
    q?: string;
    closed?: boolean;
    limit: number;
    offset: number;
  }): Promise<BillingPeriodRecord[]>;
  findById(id: string): Promise<BillingPeriodRecord | null>;
  findByName(name: string): Promise<BillingPeriodRecord | null>;
  create(data: CreatePeriodInput): Promise<BillingPeriodRecord>;
  update(
    id: string,
    data: UpdatePeriodInput,
  ): Promise<BillingPeriodRecord | null>;
  delete(id: string): Promise<boolean>;
}

const defaultPeriodRepo: PeriodRepo = {
  async list({ q, closed, limit, offset }) {
    const { db } = await import("../prisma/db");
    const byClosed =
      closed === undefined
        ? db.orm.public.BillingPeriod
        : db.orm.public.BillingPeriod.where({ isClosed: closed });

    const filtered = q
      ? byClosed.where((p) => p.name.ilike(`%${escapeLike(q)}%`))
      : byClosed;

    return filtered
      .orderBy((p) => p.createdAt.desc())
      .limit(limit)
      .offset(offset)
      .all();
  },

  async findById(id) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.first({ id });
  },

  async findByName(name) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.first({ name });
  },

  async create(data) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.create(data);
  },

  async update(id, data) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.where({ id }).update(data);
  },

  async delete(id) {
    const { db } = await import("../prisma/db");
    const deleted = await db.orm.public.BillingPeriod.where({ id }).delete();
    return deleted !== null;
  },
};

const periodListQuerySchema = z.object({
  q: z
    .string()
    .trim()
    .optional()
    .transform((v) => (v && v.length > 0 ? v : undefined)),
  closed: z
    .enum(["true", "false"])
    .optional()
    .transform((v) => (v === undefined ? undefined : v === "true")),
  limit: z.coerce.number().int().min(1).max(100).default(50),
  offset: z.coerce.number().int().min(0).default(0),
});

const createPeriodSchema = z.object({
  name: z.string().trim().min(1),
  startDate: isoDateSchema.nullable().optional(),
  endDate: isoDateSchema.nullable().optional(),
  defaultIssueDate: isoDateSchema.nullable().optional(),
  defaultDueDate: isoDateSchema.nullable().optional(),
  isClosed: z.boolean().default(false),
});

const updatePeriodSchema = z.object({
  name: z.string().trim().min(1).optional(),
  startDate: isoDateSchema.nullable().optional(),
  endDate: isoDateSchema.nullable().optional(),
  defaultIssueDate: isoDateSchema.nullable().optional(),
  defaultDueDate: isoDateSchema.nullable().optional(),
  isClosed: z.boolean().optional(),
});

export function createPeriodRoutes(deps?: {
  repo?: PeriodRepo;
  requireAuth?: MiddlewareHandler<{ Variables: AuthVariables }>;
}) {
  const repo = deps?.repo ?? defaultPeriodRepo;
  const authMiddleware = deps?.requireAuth ?? requireAuth;

  const router = new Hono<{ Variables: AuthVariables }>();
  router.use("*", authMiddleware);

  router.get("/", zValidator("query", periodListQuerySchema), async (c) => {
    const query = c.req.valid("query");
    const periods = await repo.list(query);
    return c.json({ periods });
  });

  router.get("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const period = await repo.findById(id);
    if (!period) {
      return c.json({ error: "Período no encontrado" }, 404);
    }
    return c.json({ period });
  });

  router.post("/", zValidator("json", createPeriodSchema), async (c) => {
    const body = c.req.valid("json");
    const existing = await repo.findByName(body.name);
    if (existing) {
      return c.json({ error: "Ya existe un período con ese nombre" }, 409);
    }

    const period = await repo.create({
      name: body.name,
      startDate: body.startDate ?? null,
      endDate: body.endDate ?? null,
      defaultIssueDate: body.defaultIssueDate ?? null,
      defaultDueDate: body.defaultDueDate ?? null,
      isClosed: body.isClosed,
    });
    return c.json({ period }, 201);
  });

  router.patch(
    "/:id",
    zValidator("param", uuidParamSchema),
    zValidator("json", updatePeriodSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const body = c.req.valid("json");

      if (body.name !== undefined) {
        const conflict = await repo.findByName(body.name);
        if (conflict && conflict.id !== id) {
          return c.json({ error: "Ya existe un período con ese nombre" }, 409);
        }
      }

      const data: UpdatePeriodInput = {
        ...(body.name !== undefined && { name: body.name }),
        ...(body.startDate !== undefined && { startDate: body.startDate }),
        ...(body.endDate !== undefined && { endDate: body.endDate }),
        ...(body.defaultIssueDate !== undefined && {
          defaultIssueDate: body.defaultIssueDate,
        }),
        ...(body.defaultDueDate !== undefined && {
          defaultDueDate: body.defaultDueDate,
        }),
        ...(body.isClosed !== undefined && { isClosed: body.isClosed }),
      };

      const period = await repo.update(id, data);
      if (!period) {
        return c.json({ error: "Período no encontrado" }, 404);
      }
      return c.json({ period });
    },
  );

  router.delete("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const deleted = await repo.delete(id);
    if (!deleted) {
      return c.json({ error: "Período no encontrado" }, 404);
    }
    return c.json({ deleted: true });
  });

  return router;
}

export const periodRoutes = createPeriodRoutes();
