import { zValidator } from "@hono/zod-validator";
import { or } from "@prisma/orm-postgres/orm-client";
import { Hono, type MiddlewareHandler } from "hono";
import { z } from "zod";
import {
  escapeLike,
  listQuerySchema,
  moneySchema,
  uuidParamSchema,
} from "../lib/validation";
import { requireAuth, type AuthVariables } from "../middleware/session";

export interface ProductRecord {
  id: string;
  code: string | null;
  name: string;
  color: string | null;
  size: string | null;
  designRef: string | null;
  defaultPrice: string;
  isActive: boolean;
  createdAt: Date;
  updatedAt: Date;
}

export interface CreateProductInput {
  code: string | null;
  name: string;
  color: string | null;
  size: string | null;
  designRef: string | null;
  defaultPrice: string;
}

export interface UpdateProductInput {
  code?: string | null;
  name?: string;
  color?: string | null;
  size?: string | null;
  designRef?: string | null;
  defaultPrice?: string;
  isActive?: boolean;
}

export interface ProductRepo {
  list(params: {
    q?: string;
    includeInactive: boolean;
    limit: number;
    offset: number;
  }): Promise<ProductRecord[]>;
  findById(id: string): Promise<ProductRecord | null>;
  create(data: CreateProductInput): Promise<ProductRecord>;
  update(id: string, data: UpdateProductInput): Promise<ProductRecord | null>;
}

const defaultProductRepo: ProductRepo = {
  async list({ q, includeInactive, limit, offset }) {
    const { db } = await import("../prisma/db");
    const base = includeInactive
      ? db.orm.public.Product
      : db.orm.public.Product.where({ isActive: true });

    const filtered = q
      ? base.where((p) => {
          const pattern = `%${escapeLike(q)}%`;
          return or(
            p.code.ilike(pattern),
            p.name.ilike(pattern),
            p.color.ilike(pattern),
            p.size.ilike(pattern),
            p.designRef.ilike(pattern),
          );
        })
      : base;

    return filtered
      .orderBy((p) => p.name.asc())
      .limit(limit)
      .offset(offset)
      .all();
  },

  async findById(id) {
    const { db } = await import("../prisma/db");
    return db.orm.public.Product.first({ id });
  },

  async create(data) {
    const { db } = await import("../prisma/db");
    return db.orm.public.Product.create(data);
  },

  async update(id, data) {
    const { db } = await import("../prisma/db");
    return db.orm.public.Product.where({ id }).update(data);
  },
};

const createProductSchema = z.object({
  code: z.string().trim().min(1).nullable().optional(),
  name: z.string().trim().min(1),
  color: z.string().trim().min(1).nullable().optional(),
  size: z.string().trim().min(1).nullable().optional(),
  designRef: z.string().trim().min(1).nullable().optional(),
  defaultPrice: moneySchema,
});

const updateProductSchema = z.object({
  code: z.string().trim().min(1).nullable().optional(),
  name: z.string().trim().min(1).optional(),
  color: z.string().trim().min(1).nullable().optional(),
  size: z.string().trim().min(1).nullable().optional(),
  designRef: z.string().trim().min(1).nullable().optional(),
  defaultPrice: moneySchema.optional(),
  isActive: z.boolean().optional(),
});

export function createProductRoutes(deps?: {
  repo?: ProductRepo;
  requireAuth?: MiddlewareHandler<{ Variables: AuthVariables }>;
}) {
  const repo = deps?.repo ?? defaultProductRepo;
  const authMiddleware = deps?.requireAuth ?? requireAuth;

  const router = new Hono<{ Variables: AuthVariables }>();
  router.use("*", authMiddleware);

  router.get("/", zValidator("query", listQuerySchema), async (c) => {
    const query = c.req.valid("query");
    const products = await repo.list(query);
    return c.json({ products });
  });

  router.get("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const product = await repo.findById(id);
    if (!product) {
      return c.json({ error: "Producto no encontrado" }, 404);
    }
    return c.json({ product });
  });

  router.post("/", zValidator("json", createProductSchema), async (c) => {
    const body = c.req.valid("json");
    const product = await repo.create({
      code: body.code ? body.code.toUpperCase() : null,
      name: body.name,
      color: body.color ?? null,
      size: body.size ?? null,
      designRef: body.designRef ?? null,
      defaultPrice: body.defaultPrice,
    });
    return c.json({ product }, 201);
  });

  router.patch(
    "/:id",
    zValidator("param", uuidParamSchema),
    zValidator("json", updateProductSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const body = c.req.valid("json");

      const data: UpdateProductInput = {
        ...(body.code !== undefined && {
          code: body.code ? body.code.toUpperCase() : null,
        }),
        ...(body.name !== undefined && { name: body.name }),
        ...(body.color !== undefined && { color: body.color }),
        ...(body.size !== undefined && { size: body.size }),
        ...(body.designRef !== undefined && { designRef: body.designRef }),
        ...(body.defaultPrice !== undefined && {
          defaultPrice: body.defaultPrice,
        }),
        ...(body.isActive !== undefined && { isActive: body.isActive }),
      };

      const product = await repo.update(id, data);
      if (!product) {
        return c.json({ error: "Producto no encontrado" }, 404);
      }
      return c.json({ product });
    },
  );

  router.delete("/:id", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const product = await repo.update(id, { isActive: false });
    if (!product) {
      return c.json({ error: "Producto no encontrado" }, 404);
    }
    return c.json({ product });
  });

  return router;
}

export const productRoutes = createProductRoutes();
