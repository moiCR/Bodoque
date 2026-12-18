import { zValidator } from "@hono/zod-validator";
import { and } from "@prisma/orm-postgres/orm-client";
import { Hono, type MiddlewareHandler } from "hono";
import { z } from "zod";
import { generateInvoicePdf, type InvoicePdfData } from "../lib/invoice-pdf";
import { invoicePdfKey, r2InvoicePdfStorage, type InvoicePdfStorage } from "../lib/r2";
import { isoDateSchema, moneySchema, uuidParamSchema } from "../lib/validation";
import { requireAuth, type AuthVariables } from "../middleware/session";

export type InvoiceStatusValue =
  | "draft"
  | "pending"
  | "partial"
  | "paid"
  | "overdue"
  | "cancelled";

export type PaymentMethodValue = "sinpe" | "transfer" | "cash" | "card" | "other";

export interface PurchaseRecord {
  id: string;
  customerId: string;
  invoiceId: string | null;
  invoiceNumber: number | null;
  invoiceStatus: InvoiceStatusValue | null;
  productId: string | null;
  purchasedAt: string;
  position: number;
  quantity: number;
  description: string;
  productCode: string | null;
  variantLabel: string | null;
  note: string | null;
  unitPrice: string;
  lineTotal: string;
  isDelivered: boolean;
  deliveredAt: Date | null;
  paidAmount: string;
  remainingAmount: string;
  paymentStatus: "pending" | "partial" | "paid";
  createdAt: Date;
}

export interface PaymentRecord {
  id: string;
  invoiceId: string | null;
  customerId?: string | null;
  invoiceItemId?: string | null;
  recordedById: string | null;
  amount: string;
  method: PaymentMethodValue;
  reference: string | null;
  paidAt: Date;
  notes: string | null;
}

export interface CustomerInvoiceRecord {
  id: string;
  invoiceNumber: number;
  customerId: string;
  periodStart: string | null;
  issueDate: string;
  dueDate: string;
  status: InvoiceStatusValue;
  subtotal: string;
  shippingCost: string;
  discount: string;
  total: string;
  paidAmount: string;
  remainingAmount: string;
  itemsCount: number;
  pdfKey: string | null;
  notes: string | null;
  items: PurchaseRecord[];
  payments: PaymentRecord[];
  createdAt: Date;
}

export interface CustomerInvoicesSummary {
  totalInvoices: number;
  paidCount: number;
  partialCount: number;
  pendingCount: number;
  uninvoicedCount: number;
  uninvoicedTotal: string;
  lastInvoiceIssueDate: string | null;
}

export interface BillingCustomerInfo {
  id: string;
  name: string;
  phone: string | null;
  address: string | null;
  defaultShipping: string;
}

export interface CreatePurchaseInput {
  customerId: string;
  productId: string | null;
  purchasedAt: string;
  quantity: number;
  description: string;
  productCode: string | null;
  variantLabel: string | null;
  note: string | null;
  unitPrice: string;
  lineTotal: string;
}

export interface CreateGeneratedInvoiceInput {
  customerId: string;
  createdById: string | null;
  periodStart: string | null;
  issueDate: string;
  dueDate: string;
  status: InvoiceStatusValue;
  subtotal: string;
  shippingCost: string;
  discount: string;
  total: string;
  prepaidAmount: string;
  notes: string | null;
  itemIds: string[];
}

export interface ApplyPurchasePaymentInput {
  recordedById: string | null;
  markFull?: boolean;
  amount?: string;
  method: PaymentMethodValue;
  reference: string | null;
  notes: string | null;
}

export interface CreatePaymentInput {
  invoiceId: string;
  invoiceItemId?: string | null;
  recordedById: string | null;
  amount: string;
  method: PaymentMethodValue;
  reference: string | null;
  notes: string | null;
}

export interface CustomerBillingRepo {
  findCustomer(id: string): Promise<BillingCustomerInfo | null>;
  listPurchases(customerId: string): Promise<PurchaseRecord[]>;
  findPurchase(customerId: string, purchaseId: string): Promise<PurchaseRecord | null>;
  createPurchase(data: CreatePurchaseInput): Promise<PurchaseRecord>;
  updatePurchaseDelivered(
    customerId: string,
    purchaseId: string,
    isDelivered: boolean,
  ): Promise<PurchaseRecord | null>;
  applyPurchasePayment(
    customerId: string,
    purchaseId: string,
    data: ApplyPurchasePaymentInput,
  ): Promise<PurchaseRecord | null>;
  deletePurchase(purchaseId: string): Promise<void>;
  listInvoices(customerId: string): Promise<CustomerInvoiceRecord[]>;
  findInvoice(customerId: string, invoiceId: string): Promise<CustomerInvoiceRecord | null>;
  createGeneratedInvoice(data: CreateGeneratedInvoiceInput): Promise<CustomerInvoiceRecord>;
  updateInvoicePdfKey(invoiceId: string, pdfKey: string | null): Promise<void>;
  recordPayment(
    customerId: string,
    payment: CreatePaymentInput,
    nextStatus: InvoiceStatusValue,
  ): Promise<{ invoice: CustomerInvoiceRecord; payment: PaymentRecord } | null>;
}

export function toCents(val: string | number | null | undefined): number {
  if (val == null) return 0;
  const num = typeof val === "number" ? val : Number(val);
  if (!Number.isFinite(num)) return 0;
  return Math.round(num * 100);
}

export function computeInvoicePaymentState(
  total: string | number,
  payments: Array<{ amount: string | number }>,
): {
  paidAmount: string;
  remainingAmount: string;
  status: "pending" | "partial" | "paid";
} {
  const totalCents = Math.max(0, toCents(total));
  let paidCents = 0;
  for (const p of payments) {
    paidCents += Math.max(0, toCents(p.amount));
  }
  const remainingCents = Math.max(0, totalCents - paidCents);
  const status: "pending" | "partial" | "paid" =
    remainingCents === 0 && (totalCents === 0 || paidCents > 0)
      ? "paid"
      : paidCents > 0
        ? "partial"
        : "pending";

  return {
    paidAmount: (paidCents / 100).toFixed(2),
    remainingAmount: (remainingCents / 100).toFixed(2),
    status,
  };
}

export function enrichPurchasePayment(
  lineTotal: string | number,
  paidAmount: string | number,
): {
  paidAmount: string;
  remainingAmount: string;
  paymentStatus: "pending" | "partial" | "paid";
} {
  const totalCents = Math.max(0, toCents(lineTotal));
  const paidCents = Math.min(totalCents, Math.max(0, toCents(paidAmount)));
  const remainingCents = Math.max(0, totalCents - paidCents);
  const paymentStatus: "pending" | "partial" | "paid" =
    remainingCents === 0 ? "paid" : paidCents > 0 ? "partial" : "pending";

  return {
    paidAmount: (paidCents / 100).toFixed(2),
    remainingAmount: (remainingCents / 100).toFixed(2),
    paymentStatus,
  };
}

type RawPurchaseItem = {
  id: string;
  customerId: string;
  invoiceId: string | null;
  productId: string | null;
  purchasedAt: string;
  position: number;
  quantity: number;
  description: string;
  productCode: string | null;
  variantLabel: string | null;
  note: string | null;
  unitPrice: string;
  lineTotal: string;
  isDelivered: boolean;
  deliveredAt: Date | null;
  paidAmount: string;
  createdAt: Date;
};

function mapPurchaseRow(
  item: RawPurchaseItem,
  invoiceNumber: number | null,
  invoiceStatus: InvoiceStatusValue | null,
): PurchaseRecord {
  return {
    ...item,
    invoiceNumber,
    invoiceStatus,
    ...enrichPurchasePayment(item.lineTotal, item.paidAmount),
  };
}

export function todayIsoDate(): string {
  return new Date().toISOString().slice(0, 10);
}

export function addDaysIsoDate(isoDate: string, days: number): string {
  const dt = new Date(`${isoDate}T00:00:00Z`);
  if (Number.isNaN(dt.getTime())) return isoDate;
  dt.setUTCDate(dt.getUTCDate() + days);
  return dt.toISOString().slice(0, 10);
}

function mapInvoiceRow(row: {
  id: string;
  invoiceNumber: number;
  customerId: string;
  periodStart: string | null;
  issueDate: string;
  dueDate: string;
  status: InvoiceStatusValue;
  subtotal: string;
  shippingCost: string;
  discount: string;
  total: string;
  pdfKey: string | null;
  notes: string | null;
  createdAt: Date;
  items: RawPurchaseItem[];
  payments: Array<{
    id: string;
    invoiceId: string | null;
    customerId?: string | null;
    invoiceItemId?: string | null;
    recordedById: string | null;
    amount: string;
    method: PaymentMethodValue;
    reference: string | null;
    paidAt: Date;
    notes: string | null;
  }>;
}): CustomerInvoiceRecord {
  const paymentState = computeInvoicePaymentState(row.total, row.payments);
  const effectiveStatus: InvoiceStatusValue =
    row.status === "cancelled" || row.status === "draft" || row.status === "overdue"
      ? row.status
      : paymentState.status;

  let itemsCount = 0;
  const items: PurchaseRecord[] = row.items.map((item) => {
    itemsCount += item.quantity;
    return mapPurchaseRow(item, row.invoiceNumber, effectiveStatus);
  });

  return {
    id: row.id,
    invoiceNumber: row.invoiceNumber,
    customerId: row.customerId,
    periodStart: row.periodStart,
    issueDate: row.issueDate,
    dueDate: row.dueDate,
    status: effectiveStatus,
    subtotal: row.subtotal,
    shippingCost: row.shippingCost,
    discount: row.discount,
    total: row.total,
    paidAmount: paymentState.paidAmount,
    remainingAmount: paymentState.remainingAmount,
    itemsCount,
    pdfKey: row.pdfKey ?? null,
    notes: row.notes,
    items,
    payments: row.payments,
    createdAt: row.createdAt,
  };
}

const defaultBillingRepo: CustomerBillingRepo = {
  async findCustomer(id) {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.Customer.select(
      "id",
      "name",
      "phone",
      "address",
      "defaultShipping",
    )
      .where({ id })
      .first();
    return row ?? null;
  },

  async listPurchases(customerId) {
    const { db } = await import("../prisma/db");
    const rows = await db.orm.public.InvoiceItem.where({ customerId })
      .include("invoice", (inv) => inv.select("invoiceNumber", "status"))
      .orderBy([(i) => i.purchasedAt.desc(), (i) => i.createdAt.desc()])
      .all();

    return rows.map(({ invoice, ...item }) =>
      mapPurchaseRow(item, invoice?.invoiceNumber ?? null, invoice?.status ?? null),
    );
  },

  async findPurchase(customerId, purchaseId) {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.InvoiceItem.where((i) =>
      and(i.id.eq(purchaseId), i.customerId.eq(customerId)),
    )
      .include("invoice", (inv) => inv.select("invoiceNumber", "status"))
      .first();

    if (!row) return null;
    const { invoice, ...item } = row;
    return mapPurchaseRow(item, invoice?.invoiceNumber ?? null, invoice?.status ?? null);
  },

  async createPurchase(data) {
    const { db } = await import("../prisma/db");
    const created = await db.orm.public.InvoiceItem.create({
      customerId: data.customerId,
      invoiceId: null,
      productId: data.productId,
      purchasedAt: data.purchasedAt,
      position: 0,
      quantity: data.quantity,
      description: data.description,
      productCode: data.productCode,
      variantLabel: data.variantLabel,
      note: data.note,
      unitPrice: data.unitPrice,
      lineTotal: data.lineTotal,
    });

    return mapPurchaseRow(created, null, null);
  },

  async updatePurchaseDelivered(customerId, purchaseId, isDelivered) {
    const { db } = await import("../prisma/db");
    const existing = await this.findPurchase(customerId, purchaseId);
    if (!existing) return null;

    await db.orm.public.InvoiceItem.where({ id: purchaseId }).update({
      isDelivered,
      deliveredAt: isDelivered ? (existing.deliveredAt ?? new Date()) : null,
    });

    return this.findPurchase(customerId, purchaseId);
  },

  async applyPurchasePayment(customerId, purchaseId, data) {
    const { db } = await import("../prisma/db");
    const existing = await this.findPurchase(customerId, purchaseId);
    if (!existing) return null;

    const totalCents = Math.max(0, toCents(existing.lineTotal));
    const currentPaidCents = Math.min(totalCents, Math.max(0, toCents(existing.paidAmount)));
    const remainingCents = Math.max(0, totalCents - currentPaidCents);
    const deltaCents = data.markFull
      ? remainingCents
      : Math.min(remainingCents, Math.max(0, toCents(data.amount)));

    if (deltaCents > 0) {
      const deltaStr = (deltaCents / 100).toFixed(2);
      const nextPaidStr = ((currentPaidCents + deltaCents) / 100).toFixed(2);
      await db.orm.public.InvoiceItem.where({ id: purchaseId }).update({
        paidAmount: nextPaidStr,
      });

      if (existing.invoiceId) {
        const inv = await this.findInvoice(customerId, existing.invoiceId);
        if (inv && inv.status !== "cancelled") {
          const nextState = computeInvoicePaymentState(inv.total, [
            ...inv.payments,
            { amount: deltaStr },
          ]);
          await this.recordPayment(
            customerId,
            {
              invoiceId: existing.invoiceId,
              invoiceItemId: purchaseId,
              recordedById: data.recordedById,
              amount: deltaStr,
              method: data.method,
              reference: data.reference,
              notes: data.notes ?? `Abono compra: ${existing.description}`,
            },
            nextState.status,
          );
        }
      } else {
        await db.orm.public.Payment.create({
          customerId,
          invoiceId: null,
          invoiceItemId: purchaseId,
          recordedById: data.recordedById,
          amount: deltaStr,
          method: data.method,
          reference: data.reference,
          notes: data.notes ?? `Abono compra: ${existing.description}`,
        });
      }
    }

    return this.findPurchase(customerId, purchaseId);
  },

  async deletePurchase(purchaseId) {
    const { db } = await import("../prisma/db");
    await db.orm.public.Payment.where((p) =>
      and(p.invoiceItemId.eq(purchaseId), p.invoiceId.isNull()),
    ).delete();
    await db.orm.public.InvoiceItem.where({ id: purchaseId }).delete();
  },

  async listInvoices(customerId) {
    const { db } = await import("../prisma/db");
    const rows = await db.orm.public.Invoice.where({ customerId })
      .include("items", (items) =>
        items.orderBy([(i) => i.position.asc(), (i) => i.purchasedAt.asc()]),
      )
      .include("payments", (payments) => payments.orderBy((p) => p.paidAt.desc()))
      .orderBy([(inv) => inv.issueDate.desc(), (inv) => inv.invoiceNumber.desc()])
      .all();

    return rows.map(mapInvoiceRow);
  },

  async findInvoice(customerId, invoiceId) {
    const { db } = await import("../prisma/db");
    const row = await db.orm.public.Invoice.where((inv) =>
      and(inv.id.eq(invoiceId), inv.customerId.eq(customerId)),
    )
      .include("items", (items) =>
        items.orderBy([(i) => i.position.asc(), (i) => i.purchasedAt.asc()]),
      )
      .include("payments", (payments) => payments.orderBy((p) => p.paidAt.desc()))
      .first();

    return row ? mapInvoiceRow(row) : null;
  },

  async createGeneratedInvoice(data) {
    const { db } = await import("../prisma/db");
    const created = await db.orm.public.Invoice.create({
      customerId: data.customerId,
      createdById: data.createdById,
      periodStart: data.periodStart,
      issueDate: data.issueDate,
      dueDate: data.dueDate,
      status: data.status,
      subtotal: data.subtotal,
      shippingCost: data.shippingCost,
      discount: data.discount,
      total: data.total,
      notes: data.notes,
    });

    let linkedPrepaidCents = 0;
    for (let pos = 0; pos < data.itemIds.length; pos += 1) {
      const itemId = data.itemIds[pos]!;
      await db.orm.public.InvoiceItem.where({ id: itemId }).update({
        invoiceId: created.id,
        position: pos,
      });

      const uninvoicedPayments = await db.orm.public.Payment.where((p) =>
        and(p.invoiceItemId.eq(itemId), p.invoiceId.isNull()),
      ).all();

      for (const payment of uninvoicedPayments) {
        linkedPrepaidCents += Math.max(0, toCents(payment.amount));
        await db.orm.public.Payment.where({ id: payment.id }).update({
          invoiceId: created.id,
          customerId: data.customerId,
        });
      }
    }

    const residualPrepaidCents = toCents(data.prepaidAmount) - linkedPrepaidCents;
    if (residualPrepaidCents > 0) {
      await db.orm.public.Payment.create({
        customerId: data.customerId,
        invoiceId: created.id,
        recordedById: data.createdById,
        amount: (residualPrepaidCents / 100).toFixed(2),
        method: "other",
        reference: null,
        notes: "Abonos previos en compras",
      });
    }

    const full = await this.findInvoice(data.customerId, created.id);
    if (!full) {
      throw new Error("No se pudo cargar la factura recién generada");
    }
    return full;
  },

  async recordPayment(customerId, payment, nextStatus) {
    const { db } = await import("../prisma/db");
    const createdPayment = await db.orm.public.Payment.create({
      customerId,
      invoiceId: payment.invoiceId,
      invoiceItemId: payment.invoiceItemId ?? null,
      recordedById: payment.recordedById,
      amount: payment.amount,
      method: payment.method,
      reference: payment.reference,
      notes: payment.notes,
    });

    const updatedInvoice = await db.orm.public.Invoice.where({ id: payment.invoiceId }).update({
      status: nextStatus,
      pdfKey: null,
    });

    if (updatedInvoice?.periodId) {
      await db.orm.public.BillingPeriod.where({ id: updatedInvoice.periodId }).update({
        pdfKey: null,
      });
    }

    const invoice = await this.findInvoice(customerId, payment.invoiceId);
    if (!invoice) return null;

    return {
      invoice,
      payment: createdPayment,
    };
  },

  async updateInvoicePdfKey(invoiceId, pdfKey) {
    const { db } = await import("../prisma/db");
    await db.orm.public.Invoice.where({ id: invoiceId }).update({
      pdfKey,
    });
  },
};

const purchaseIdParamSchema = z.object({
  id: z.string().uuid(),
  purchaseId: z.string().uuid(),
});

const invoiceIdParamSchema = z.object({
  id: z.string().uuid(),
  invoiceId: z.string().uuid(),
});

const createPurchaseSchema = z.object({
  productId: z.string().uuid().nullable().optional(),
  description: z.string().trim().min(1),
  productCode: z.string().trim().min(1).nullable().optional(),
  variantLabel: z.string().trim().min(1).nullable().optional(),
  note: z.string().trim().min(1).nullable().optional(),
  quantity: z.coerce.number().int().min(1).default(1),
  unitPrice: moneySchema,
  purchasedAt: isoDateSchema.optional(),
});

const generateInvoiceSchema = z.object({
  issueDate: isoDateSchema.optional(),
  dueDate: isoDateSchema.optional(),
  shippingCost: moneySchema.optional(),
  discount: moneySchema.default("0.00"),
  notes: z.string().trim().min(1).nullable().optional(),
});

const createPaymentSchema = z.object({
  amount: moneySchema.refine((v) => Number(v) > 0, "El abono debe ser mayor a 0"),
  method: z.enum(["sinpe", "transfer", "cash", "card", "other"]).default("sinpe"),
  reference: z.string().trim().min(1).nullable().optional(),
  notes: z.string().trim().min(1).nullable().optional(),
});

const updatePurchaseDeliverySchema = z.object({
  isDelivered: z.boolean(),
});

const payPurchaseSchema = z
  .object({
    markFull: z.boolean().optional(),
    amount: moneySchema.optional(),
    method: z.enum(["sinpe", "transfer", "cash", "card", "other"]).default("sinpe"),
    reference: z.string().trim().min(1).nullable().optional(),
    notes: z.string().trim().min(1).nullable().optional(),
  })
  .refine((v) => v.markFull === true || (v.amount != null && Number(v.amount) > 0), {
    message: "Indica el monto a abonar o marca como pagado",
  });

function summarizePurchases(purchases: PurchaseRecord[]) {
  let totalCount = 0;
  let uninvoicedCount = 0;
  let uninvoicedCents = 0;

  for (const p of purchases) {
    totalCount += p.quantity;
    if (!p.invoiceId) {
      uninvoicedCount += p.quantity;
      uninvoicedCents += toCents(p.lineTotal);
    }
  }

  return {
    totalCount,
    uninvoicedCount,
    uninvoicedTotal: (uninvoicedCents / 100).toFixed(2),
  };
}

function summarizeInvoices(
  invoices: CustomerInvoiceRecord[],
  purchases: PurchaseRecord[],
): CustomerInvoicesSummary {
  let paidCount = 0;
  let partialCount = 0;
  let pendingCount = 0;
  let lastInvoiceIssueDate: string | null = null;

  for (const inv of invoices) {
    if (inv.status === "cancelled") continue;
    if (!lastInvoiceIssueDate || inv.issueDate > lastInvoiceIssueDate) {
      lastInvoiceIssueDate = inv.issueDate;
    }
    if (inv.status === "paid") paidCount += 1;
    else if (inv.status === "partial") partialCount += 1;
    else if (inv.status === "pending" || inv.status === "overdue") pendingCount += 1;
  }

  const purchaseStats = summarizePurchases(purchases);

  return {
    totalInvoices: invoices.filter((i) => i.status !== "cancelled").length,
    paidCount,
    partialCount,
    pendingCount,
    uninvoicedCount: purchaseStats.uninvoicedCount,
    uninvoicedTotal: purchaseStats.uninvoicedTotal,
    lastInvoiceIssueDate,
  };
}

function buildInvoicePdfData(
  customer: BillingCustomerInfo,
  invoice: CustomerInvoiceRecord,
): InvoicePdfData {
  return {
    invoiceNumber: invoice.invoiceNumber,
    customerName: customer.name,
    issueDate: invoice.issueDate,
    dueDate: invoice.dueDate,
    items: invoice.items.map((item) => ({
      quantity: item.quantity,
      description: item.description,
      productCode: item.productCode,
      variantLabel: item.variantLabel,
      note: item.note,
      unitPrice: item.unitPrice,
      lineTotal: item.lineTotal,
    })),
    subtotal: invoice.subtotal,
    shippingCost: invoice.shippingCost,
    discount: invoice.discount,
    total: invoice.total,
    paidAmount: invoice.paidAmount,
    remainingAmount: invoice.remainingAmount,
    notes: invoice.notes,
  };
}

export function createCustomerBillingRoutes(deps?: {
  repo?: CustomerBillingRepo;
  requireAuth?: MiddlewareHandler<{ Variables: AuthVariables }>;
  generatePdf?: (data: InvoicePdfData) => Promise<Uint8Array>;
  storage?: InvoicePdfStorage;
}) {
  const repo = deps?.repo ?? defaultBillingRepo;
  const authMiddleware = deps?.requireAuth ?? requireAuth;
  const generatePdf = deps?.generatePdf ?? generateInvoicePdf;
  const storage = deps?.storage ?? r2InvoicePdfStorage;

  const router = new Hono<{ Variables: AuthVariables }>();
  router.use("*", authMiddleware);

  router.get("/:id/purchases", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const customer = await repo.findCustomer(id);
    if (!customer) {
      return c.json({ error: "Cliente no encontrado" }, 404);
    }
    const purchases = await repo.listPurchases(id);
    return c.json({ purchases, summary: summarizePurchases(purchases) });
  });

  router.post(
    "/:id/purchases",
    zValidator("param", uuidParamSchema),
    zValidator("json", createPurchaseSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const customer = await repo.findCustomer(id);
      if (!customer) {
        return c.json({ error: "Cliente no encontrado" }, 404);
      }

      const body = c.req.valid("json");
      const unitCents = toCents(body.unitPrice);
      const lineTotal = ((unitCents * body.quantity) / 100).toFixed(2);

      const purchase = await repo.createPurchase({
        customerId: id,
        productId: body.productId ?? null,
        purchasedAt: body.purchasedAt ?? todayIsoDate(),
        quantity: body.quantity,
        description: body.description,
        productCode: body.productCode ?? null,
        variantLabel: body.variantLabel ?? null,
        note: body.note ?? null,
        unitPrice: body.unitPrice,
        lineTotal,
      });

      return c.json({ purchase }, 201);
    },
  );

  router.delete(
    "/:id/purchases/:purchaseId",
    zValidator("param", purchaseIdParamSchema),
    async (c) => {
      const { id, purchaseId } = c.req.valid("param");
      const purchase = await repo.findPurchase(id, purchaseId);
      if (!purchase) {
        return c.json({ error: "Compra no encontrada" }, 404);
      }
      if (purchase.invoiceId) {
        return c.json({ error: "No se puede eliminar una compra ya facturada" }, 409);
      }
      await repo.deletePurchase(purchaseId);
      return c.json({ deleted: true });
    },
  );

  router.patch(
    "/:id/purchases/:purchaseId",
    zValidator("param", purchaseIdParamSchema),
    zValidator("json", updatePurchaseDeliverySchema),
    async (c) => {
      const { id, purchaseId } = c.req.valid("param");
      const body = c.req.valid("json");
      const purchase = await repo.updatePurchaseDelivered(id, purchaseId, body.isDelivered);
      if (!purchase) {
        return c.json({ error: "Compra no encontrada" }, 404);
      }
      return c.json({ purchase });
    },
  );

  router.post(
    "/:id/purchases/:purchaseId/pay",
    zValidator("param", purchaseIdParamSchema),
    zValidator("json", payPurchaseSchema),
    async (c) => {
      const { id, purchaseId } = c.req.valid("param");
      const existing = await repo.findPurchase(id, purchaseId);
      if (!existing) {
        return c.json({ error: "Compra no encontrada" }, 404);
      }
      if (existing.paymentStatus === "paid") {
        return c.json({ error: "Esta compra ya está pagada en su totalidad" }, 409);
      }

      const body = c.req.valid("json");
      const user = c.get("user");
      const purchase = await repo.applyPurchasePayment(id, purchaseId, {
        recordedById: user?.id ?? null,
        markFull: body.markFull,
        amount: body.amount,
        method: body.method,
        reference: body.reference ?? null,
        notes: body.notes ?? null,
      });

      if (!purchase) {
        return c.json({ error: "Compra no encontrada" }, 404);
      }
      return c.json({ purchase });
    },
  );

  router.get("/:id/invoices", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const customer = await repo.findCustomer(id);
    if (!customer) {
      return c.json({ error: "Cliente no encontrado" }, 404);
    }
    const [invoices, purchases] = await Promise.all([
      repo.listInvoices(id),
      repo.listPurchases(id),
    ]);

    return c.json({
      invoices,
      summary: summarizeInvoices(invoices, purchases),
    });
  });

  router.post(
    "/:id/invoices/generate",
    zValidator("param", uuidParamSchema),
    zValidator("json", generateInvoiceSchema),
    async (c) => {
      const { id } = c.req.valid("param");
      const customer = await repo.findCustomer(id);
      if (!customer) {
        return c.json({ error: "Cliente no encontrado" }, 404);
      }

      const body = c.req.valid("json");
      const issueDate = body.issueDate ?? todayIsoDate();
      const dueDate = body.dueDate ?? addDaysIsoDate(issueDate, 7);

      const [invoices, purchases] = await Promise.all([
        repo.listInvoices(id),
        repo.listPurchases(id),
      ]);

      const lastIssueDate = summarizeInvoices(invoices, purchases).lastInvoiceIssueDate;
      const pendingItems = purchases
        .filter((p) => !p.invoiceId && p.purchasedAt <= issueDate)
        .sort((a, b) => a.purchasedAt.localeCompare(b.purchasedAt));

      if (pendingItems.length === 0) {
        return c.json(
          { error: "No hay compras pendientes de facturar hasta esa fecha" },
          400,
        );
      }

      let subtotalCents = 0;
      let prepaidCents = 0;
      for (const item of pendingItems) {
        const lineCents = toCents(item.lineTotal);
        subtotalCents += lineCents;
        prepaidCents += Math.min(lineCents, Math.max(0, toCents(item.paidAmount)));
      }

      const shippingCost = body.shippingCost ?? customer.defaultShipping;
      const shippingCents = toCents(shippingCost);
      const discountCents = toCents(body.discount);
      const totalCents = Math.max(0, subtotalCents + shippingCents - discountCents);
      const appliedPrepaidCents = Math.min(totalCents, prepaidCents);
      const initialPaymentState = computeInvoicePaymentState(
        (totalCents / 100).toFixed(2),
        appliedPrepaidCents > 0
          ? [{ amount: (appliedPrepaidCents / 100).toFixed(2) }]
          : [],
      );

      const user = c.get("user");
      const invoice = await repo.createGeneratedInvoice({
        customerId: id,
        createdById: user?.id ?? null,
        periodStart: lastIssueDate ?? pendingItems[0]!.purchasedAt,
        issueDate,
        dueDate,
        status: totalCents === 0 ? "paid" : initialPaymentState.status,
        subtotal: (subtotalCents / 100).toFixed(2),
        shippingCost,
        discount: body.discount,
        total: (totalCents / 100).toFixed(2),
        prepaidAmount: (appliedPrepaidCents / 100).toFixed(2),
        notes: body.notes ?? null,
        itemIds: pendingItems.map((i) => i.id),
      });

      try {
        const pdfBytes = await generatePdf(buildInvoicePdfData(customer, invoice));
        const key = invoicePdfKey(customer.id, invoice.invoiceNumber);
        await storage.upload(key, pdfBytes);
        await repo.updateInvoicePdfKey(invoice.id, key);
        invoice.pdfKey = key;
      } catch (error) {
        console.error("No se pudo subir la factura generada a R2:", error);
      }

      return c.json({ invoice }, 201);
    },
  );

  router.post(
    "/:id/invoices/:invoiceId/payments",
    zValidator("param", invoiceIdParamSchema),
    zValidator("json", createPaymentSchema),
    async (c) => {
      const { id, invoiceId } = c.req.valid("param");
      const invoice = await repo.findInvoice(id, invoiceId);
      if (!invoice) {
        return c.json({ error: "Factura no encontrada" }, 404);
      }
      if (invoice.status === "cancelled") {
        return c.json({ error: "No se pueden registrar abonos en una factura cancelada" }, 409);
      }

      const body = c.req.valid("json");
      const nextState = computeInvoicePaymentState(invoice.total, [
        ...invoice.payments,
        { amount: body.amount },
      ]);

      const user = c.get("user");
      const recorded = await repo.recordPayment(
        id,
        {
          invoiceId,
          recordedById: user?.id ?? null,
          amount: body.amount,
          method: body.method,
          reference: body.reference ?? null,
          notes: body.notes ?? null,
        },
        nextState.status,
      );

      if (!recorded) {
        return c.json({ error: "Factura no encontrada" }, 404);
      }

      return c.json(recorded, 201);
    },
  );

  router.get(
    "/:id/invoices/:invoiceId/pdf",
    zValidator("param", invoiceIdParamSchema),
    async (c) => {
      const { id, invoiceId } = c.req.valid("param");
      const [customer, invoice] = await Promise.all([
        repo.findCustomer(id),
        repo.findInvoice(id, invoiceId),
      ]);
      if (!customer || !invoice) {
        return c.json({ error: "Factura no encontrada" }, 404);
      }

      const forceRefresh = c.req.query("refresh") === "1";
      const headersBase = {
        "Content-Type": "application/pdf",
        "Content-Disposition": `attachment; filename="Factura-Bodoque-${invoice.invoiceNumber}.pdf"`,
      };

      if (!forceRefresh && invoice.pdfKey) {
        try {
          const cached = await storage.download(invoice.pdfKey);
          if (cached) {
            return c.body(new Uint8Array(cached), 200, {
              ...headersBase,
              "X-PDF-Cache": "HIT",
            });
          }
        } catch (error) {
          console.error("Error descargando factura desde R2:", error);
        }
      }

      const pdfBytes = await generatePdf(buildInvoicePdfData(customer, invoice));
      const key = invoice.pdfKey ?? invoicePdfKey(customer.id, invoice.invoiceNumber);
      try {
        await storage.upload(key, pdfBytes);
        if (invoice.pdfKey !== key) {
          await repo.updateInvoicePdfKey(invoice.id, key);
        }
      } catch (error) {
        console.error("Error guardando factura PDF en R2:", error);
      }

      return c.body(new Uint8Array(pdfBytes), 200, {
        ...headersBase,
        "X-PDF-Cache": "MISS",
      });
    },
  );

  return router;
}
