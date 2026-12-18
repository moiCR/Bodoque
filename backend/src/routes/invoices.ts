import { zValidator } from "@hono/zod-validator";
import { and } from "@prisma/orm-postgres/orm-client";
import { Hono, type MiddlewareHandler } from "hono";
import { z } from "zod";
import {
  formatSpanishDateUpper,
  generateBatchInvoicesPdf,
  type InvoicePdfData,
} from "../lib/invoice-pdf";
import { batchPdfKey, r2InvoicePdfStorage, type InvoicePdfStorage } from "../lib/r2";
import { isoDateSchema, uuidParamSchema } from "../lib/validation";
import { requireAuth, type AuthVariables } from "../middleware/session";
import {
  addDaysIsoDate,
  computeInvoicePaymentState,
  toCents,
  todayIsoDate,
  type InvoiceStatusValue,
  type PaymentRecord,
  type PurchaseRecord,
} from "./customer-billing";

export interface GlobalInvoiceBatch {
  id: string;
  name: string;
  startDate: string | null;
  endDate: string | null;
  defaultIssueDate: string | null;
  defaultDueDate: string | null;
  pdfKey: string | null;
  isClosed: boolean;
  invoicesCount: number;
  itemsCount: number;
  paidCount: number;
  partialCount: number;
  pendingCount: number;
  totalAmount: string;
  paidAmount: string;
  remainingAmount: string;
  createdAt: Date;
}

export interface GlobalInvoiceRecord {
  id: string;
  invoiceNumber: number;
  customerId: string;
  customerName: string;
  customerPhone: string | null;
  customerAddress: string | null;
  periodId: string | null;
  periodName: string | null;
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

export interface GlobalInvoicesSummary {
  totalBatches: number;
  totalInvoices: number;
  paidCount: number;
  partialCount: number;
  pendingCount: number;
  totalAmount: string;
  paidAmount: string;
  remainingAmount: string;
  pendingCustomersCount: number;
  pendingItemsCount: number;
  pendingTotal: string;
}

export interface GlobalPreviewCustomer {
  customerId: string;
  customerName: string;
  customerAddress: string | null;
  lastInvoiceIssueDate: string | null;
  periodStart: string;
  itemsCount: number;
  purchasesCount: number;
  subtotal: string;
  shippingCost: string;
  total: string;
  prepaidAmount: string;
  remainingAmount: string;
}

export interface PendingCustomerCandidate {
  customerId: string;
  customerName: string;
  customerPhone: string | null;
  customerAddress: string | null;
  defaultShipping: string;
  lastInvoiceIssueDate: string | null;
  purchases: Array<{
    id: string;
    purchasedAt: string;
    quantity: number;
    description: string;
    productCode: string | null;
    variantLabel: string | null;
    note: string | null;
    unitPrice: string;
    lineTotal: string;
    paidAmount: string;
  }>;
}

export interface CreateBatchInvoiceSpec {
  customerId: string;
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

export interface CreateGlobalBatchInput {
  name: string;
  startDate: string | null;
  endDate: string | null;
  issueDate: string;
  dueDate: string;
  createdById: string | null;
  invoices: CreateBatchInvoiceSpec[];
}

export interface RawBatchRow {
  id: string;
  name: string;
  startDate: string | null;
  endDate: string | null;
  defaultIssueDate: string | null;
  defaultDueDate: string | null;
  pdfKey: string | null;
  isClosed: boolean;
  createdAt: Date;
}

export interface GlobalInvoicesRepo {
  listBatches(): Promise<RawBatchRow[]>;
  findBatch(id: string): Promise<RawBatchRow | null>;
  findBatchByName(name: string): Promise<RawBatchRow | null>;
  listAllInvoices(): Promise<GlobalInvoiceRecord[]>;
  listInvoicesByBatch(periodId: string): Promise<GlobalInvoiceRecord[]>;
  listPendingCustomers(issueDate: string): Promise<PendingCustomerCandidate[]>;
  createGlobalBatch(
    data: CreateGlobalBatchInput,
  ): Promise<{ batch: RawBatchRow; invoices: GlobalInvoiceRecord[] }>;
  updateBatchPdfKey(batchId: string, pdfKey: string | null): Promise<void>;
}

type RawInvoiceRowInput = {
  id: string;
  invoiceNumber: number;
  customerId: string;
  periodId: string | null;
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
  customer: {
    id: string;
    name: string;
    phone: string | null;
    address: string | null;
  };
  period?: {
    id: string;
    name: string;
  } | null;
  items: Array<{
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
  }>;
  payments: PaymentRecord[];
};

function mapGlobalInvoiceRow(row: RawInvoiceRowInput): GlobalInvoiceRecord {
  const paymentState = computeInvoicePaymentState(row.total, row.payments);
  const effectiveStatus: InvoiceStatusValue =
    row.status === "cancelled" || row.status === "draft" || row.status === "overdue"
      ? row.status
      : paymentState.status;

  let itemsCount = 0;
  const items: PurchaseRecord[] = row.items.map((item) => {
    itemsCount += item.quantity;
    const lineCents = Math.max(0, toCents(item.lineTotal));
    const paidCents = Math.min(lineCents, Math.max(0, toCents(item.paidAmount)));
    const remainingCents = Math.max(0, lineCents - paidCents);
    const paymentStatus: "pending" | "partial" | "paid" =
      remainingCents === 0 ? "paid" : paidCents > 0 ? "partial" : "pending";
    return {
      ...item,
      invoiceNumber: row.invoiceNumber,
      invoiceStatus: effectiveStatus,
      paidAmount: (paidCents / 100).toFixed(2),
      remainingAmount: (remainingCents / 100).toFixed(2),
      paymentStatus,
    };
  });

  return {
    id: row.id,
    invoiceNumber: row.invoiceNumber,
    customerId: row.customerId,
    customerName: row.customer.name,
    customerPhone: row.customer.phone,
    customerAddress: row.customer.address,
    periodId: row.periodId,
    periodName: row.period?.name ?? null,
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

const defaultGlobalInvoicesRepo: GlobalInvoicesRepo = {
  async listBatches() {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.orderBy((p) => p.createdAt.desc()).all();
  },

  async findBatch(id) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.first({ id });
  },

  async findBatchByName(name) {
    const { db } = await import("../prisma/db");
    return db.orm.public.BillingPeriod.first({ name });
  },

  async listAllInvoices() {
    const { db } = await import("../prisma/db");
    const rows = await db.orm.public.Invoice.include("customer", (c) =>
      c.select("id", "name", "phone", "address"),
    )
      .include("period", (p) => p.select("id", "name"))
      .include("items", (items) =>
        items.orderBy([(i) => i.position.asc(), (i) => i.purchasedAt.asc()]),
      )
      .include("payments", (payments) => payments.orderBy((p) => p.paidAt.desc()))
      .orderBy([(inv) => inv.issueDate.desc(), (inv) => inv.invoiceNumber.desc()])
      .all();

    return rows.map((row) => mapGlobalInvoiceRow(row as unknown as RawInvoiceRowInput));
  },

  async listInvoicesByBatch(periodId) {
    const { db } = await import("../prisma/db");
    const rows = await db.orm.public.Invoice.where({ periodId })
      .include("customer", (c) => c.select("id", "name", "phone", "address"))
      .include("period", (p) => p.select("id", "name"))
      .include("items", (items) =>
        items.orderBy([(i) => i.position.asc(), (i) => i.purchasedAt.asc()]),
      )
      .include("payments", (payments) => payments.orderBy((p) => p.paidAt.desc()))
      .orderBy((inv) => inv.invoiceNumber.asc())
      .all();

    return rows.map((row) => mapGlobalInvoiceRow(row as unknown as RawInvoiceRowInput));
  },

  async listPendingCustomers(issueDate) {
    const { db } = await import("../prisma/db");
    const customers = await db.orm.public.Customer.include("purchases", (p) =>
      p
        .where((item) => and(item.invoiceId.isNull(), item.purchasedAt.lte(issueDate)))
        .orderBy([(i) => i.purchasedAt.asc(), (i) => i.createdAt.asc()]),
    )
      .include("invoices", (inv) =>
        inv
          .select("issueDate", "status")
          .where((i) => i.status.neq("cancelled")),
      )
      .orderBy((c) => c.name.asc())
      .all();

    return customers
      .filter((c) => c.purchases.length > 0)
      .map((c) => {
        let lastInvoiceIssueDate: string | null = null;
        for (const inv of c.invoices) {
          if (!lastInvoiceIssueDate || inv.issueDate > lastInvoiceIssueDate) {
            lastInvoiceIssueDate = inv.issueDate;
          }
        }
        return {
          customerId: c.id,
          customerName: c.name,
          customerPhone: c.phone,
          customerAddress: c.address,
          defaultShipping: c.defaultShipping,
          lastInvoiceIssueDate,
          purchases: c.purchases.map((item) => ({
            id: item.id,
            purchasedAt: item.purchasedAt,
            quantity: item.quantity,
            description: item.description,
            productCode: item.productCode,
            variantLabel: item.variantLabel,
            note: item.note,
            unitPrice: item.unitPrice,
            lineTotal: item.lineTotal,
            paidAmount: item.paidAmount,
          })),
        };
      });
  },

  async createGlobalBatch(data) {
    const { db } = await import("../prisma/db");
    const batch = await db.orm.public.BillingPeriod.create({
      name: data.name,
      startDate: data.startDate,
      endDate: data.endDate,
      defaultIssueDate: data.issueDate,
      defaultDueDate: data.dueDate,
      isClosed: false,
    });

    for (const invSpec of data.invoices) {
      const created = await db.orm.public.Invoice.create({
        customerId: invSpec.customerId,
        periodId: batch.id,
        createdById: data.createdById,
        periodStart: invSpec.periodStart,
        issueDate: invSpec.issueDate,
        dueDate: invSpec.dueDate,
        status: invSpec.status,
        subtotal: invSpec.subtotal,
        shippingCost: invSpec.shippingCost,
        discount: invSpec.discount,
        total: invSpec.total,
        notes: invSpec.notes,
      });

      let linkedPrepaidCents = 0;
      for (let pos = 0; pos < invSpec.itemIds.length; pos += 1) {
        const itemId = invSpec.itemIds[pos]!;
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
            customerId: invSpec.customerId,
          });
        }
      }

      const residualPrepaidCents = toCents(invSpec.prepaidAmount) - linkedPrepaidCents;
      if (residualPrepaidCents > 0) {
        await db.orm.public.Payment.create({
          customerId: invSpec.customerId,
          invoiceId: created.id,
          recordedById: data.createdById,
          amount: (residualPrepaidCents / 100).toFixed(2),
          method: "other",
          reference: null,
          notes: "Abonos previos en compras",
        });
      }
    }

    const invoices = await this.listInvoicesByBatch(batch.id);
    return { batch, invoices };
  },

  async updateBatchPdfKey(batchId, pdfKey) {
    const { db } = await import("../prisma/db");
    await db.orm.public.BillingPeriod.where({ id: batchId }).update({
      pdfKey,
    });
  },
};

function computeCustomerSlice(
  candidate: PendingCustomerCandidate,
  issueDate: string,
  dueDate: string,
  notes: string | null,
): {
  preview: GlobalPreviewCustomer;
  spec: CreateBatchInvoiceSpec;
} {
  let itemsCount = 0;
  let subtotalCents = 0;
  let prepaidCents = 0;

  for (const item of candidate.purchases) {
    itemsCount += item.quantity;
    const lineCents = Math.max(0, toCents(item.lineTotal));
    subtotalCents += lineCents;
    prepaidCents += Math.min(lineCents, Math.max(0, toCents(item.paidAmount)));
  }

  const shippingCents = Math.max(0, toCents(candidate.defaultShipping));
  const totalCents = subtotalCents + shippingCents;
  const appliedPrepaidCents = Math.min(totalCents, prepaidCents);
  const remainingCents = Math.max(0, totalCents - appliedPrepaidCents);
  const paymentState = computeInvoicePaymentState(
    (totalCents / 100).toFixed(2),
    appliedPrepaidCents > 0 ? [{ amount: (appliedPrepaidCents / 100).toFixed(2) }] : [],
  );
  const periodStart = candidate.lastInvoiceIssueDate ?? candidate.purchases[0]!.purchasedAt;

  return {
    preview: {
      customerId: candidate.customerId,
      customerName: candidate.customerName,
      customerAddress: candidate.customerAddress,
      lastInvoiceIssueDate: candidate.lastInvoiceIssueDate,
      periodStart,
      itemsCount,
      purchasesCount: candidate.purchases.length,
      subtotal: (subtotalCents / 100).toFixed(2),
      shippingCost: candidate.defaultShipping,
      total: (totalCents / 100).toFixed(2),
      prepaidAmount: (appliedPrepaidCents / 100).toFixed(2),
      remainingAmount: (remainingCents / 100).toFixed(2),
    },
    spec: {
      customerId: candidate.customerId,
      periodStart,
      issueDate,
      dueDate,
      status: totalCents === 0 ? "paid" : paymentState.status,
      subtotal: (subtotalCents / 100).toFixed(2),
      shippingCost: candidate.defaultShipping,
      discount: "0.00",
      total: (totalCents / 100).toFixed(2),
      prepaidAmount: (appliedPrepaidCents / 100).toFixed(2),
      notes,
      itemIds: candidate.purchases.map((p) => p.id),
    },
  };
}

function summarizeBatch(batch: RawBatchRow, invoices: GlobalInvoiceRecord[]): GlobalInvoiceBatch {
  const active = invoices.filter((i) => i.status !== "cancelled");
  let itemsCount = 0;
  let paidCount = 0;
  let partialCount = 0;
  let pendingCount = 0;
  let totalCents = 0;
  let paidCents = 0;
  let remainingCents = 0;

  for (const inv of active) {
    itemsCount += inv.itemsCount;
    totalCents += Math.max(0, toCents(inv.total));
    paidCents += Math.max(0, toCents(inv.paidAmount));
    remainingCents += Math.max(0, toCents(inv.remainingAmount));
    if (inv.status === "paid") paidCount += 1;
    else if (inv.status === "partial") partialCount += 1;
    else if (inv.status === "pending" || inv.status === "overdue") pendingCount += 1;
  }

  return {
    id: batch.id,
    name: batch.name,
    startDate: batch.startDate,
    endDate: batch.endDate,
    defaultIssueDate: batch.defaultIssueDate,
    defaultDueDate: batch.defaultDueDate,
    pdfKey: batch.pdfKey ?? null,
    isClosed: batch.isClosed,
    invoicesCount: active.length,
    itemsCount,
    paidCount,
    partialCount,
    pendingCount,
    totalAmount: (totalCents / 100).toFixed(2),
    paidAmount: (paidCents / 100).toFixed(2),
    remainingAmount: (remainingCents / 100).toFixed(2),
    createdAt: batch.createdAt,
  };
}

function buildGlobalSummary(
  batches: GlobalInvoiceBatch[],
  invoices: GlobalInvoiceRecord[],
  pendingCustomers: PendingCustomerCandidate[],
): GlobalInvoicesSummary {
  const active = invoices.filter((i) => i.status !== "cancelled");
  let paidCount = 0;
  let partialCount = 0;
  let pendingCount = 0;
  let totalCents = 0;
  let paidCents = 0;
  let remainingCents = 0;

  for (const inv of active) {
    totalCents += Math.max(0, toCents(inv.total));
    paidCents += Math.max(0, toCents(inv.paidAmount));
    remainingCents += Math.max(0, toCents(inv.remainingAmount));
    if (inv.status === "paid") paidCount += 1;
    else if (inv.status === "partial") partialCount += 1;
    else if (inv.status === "pending" || inv.status === "overdue") pendingCount += 1;
  }

  let pendingItemsCount = 0;
  let pendingCents = 0;
  for (const customer of pendingCustomers) {
    let customerSub = 0;
    for (const p of customer.purchases) {
      pendingItemsCount += p.quantity;
      customerSub += Math.max(0, toCents(p.lineTotal));
    }
    pendingCents += customerSub + Math.max(0, toCents(customer.defaultShipping));
  }

  return {
    totalBatches: batches.length,
    totalInvoices: active.length,
    paidCount,
    partialCount,
    pendingCount,
    totalAmount: (totalCents / 100).toFixed(2),
    paidAmount: (paidCents / 100).toFixed(2),
    remainingAmount: (remainingCents / 100).toFixed(2),
    pendingCustomersCount: pendingCustomers.length,
    pendingItemsCount,
    pendingTotal: (pendingCents / 100).toFixed(2),
  };
}

function toPdfData(inv: GlobalInvoiceRecord): InvoicePdfData {
  return {
    invoiceNumber: inv.invoiceNumber,
    customerName: inv.customerName,
    issueDate: inv.issueDate,
    dueDate: inv.dueDate,
    items: inv.items.map((item) => ({
      quantity: item.quantity,
      description: item.description,
      productCode: item.productCode,
      variantLabel: item.variantLabel,
      note: item.note,
      unitPrice: item.unitPrice,
      lineTotal: item.lineTotal,
    })),
    subtotal: inv.subtotal,
    shippingCost: inv.shippingCost,
    discount: inv.discount,
    total: inv.total,
    paidAmount: inv.paidAmount,
    remainingAmount: inv.remainingAmount,
    notes: inv.notes,
  };
}

function defaultBatchNameForDate(issueDate: string): string {
  const formatted = formatSpanishDateUpper(issueDate);
  const parts = formatted.toLowerCase().split(" ");
  const titleCased = parts
    .map((w) => (w.length > 0 ? w[0]!.toUpperCase() + w.slice(1) : w))
    .join(" ");
  return `Corte ${titleCased}`;
}

async function resolveUniqueBatchName(repo: GlobalInvoicesRepo, baseName: string): Promise<string> {
  if (!(await repo.findBatchByName(baseName))) {
    return baseName;
  }
  for (let suffix = 2; suffix < 100; suffix += 1) {
    const candidate = `${baseName} #${suffix}`;
    if (!(await repo.findBatchByName(candidate))) {
      return candidate;
    }
  }
  return `${baseName} (${Date.now()})`;
}

const previewQuerySchema = z.object({
  issueDate: isoDateSchema.optional(),
});

const generateGlobalBatchSchema = z.object({
  name: z.string().trim().min(1).nullable().optional(),
  issueDate: isoDateSchema.optional(),
  dueDate: isoDateSchema.optional(),
  customerIds: z.array(z.string().uuid()).optional(),
  notes: z.string().trim().min(1).nullable().optional(),
});

export function createGlobalInvoiceRoutes(deps?: {
  repo?: GlobalInvoicesRepo;
  requireAuth?: MiddlewareHandler<{ Variables: AuthVariables }>;
  generateBatchPdf?: (invoices: InvoicePdfData[]) => Promise<Uint8Array>;
  storage?: InvoicePdfStorage;
}) {
  const repo = deps?.repo ?? defaultGlobalInvoicesRepo;
  const authMiddleware = deps?.requireAuth ?? requireAuth;
  const renderBatchPdf = deps?.generateBatchPdf ?? generateBatchInvoicesPdf;
  const storage = deps?.storage ?? r2InvoicePdfStorage;

  const router = new Hono<{ Variables: AuthVariables }>();
  router.use("*", authMiddleware);

  router.get("/global", async (c) => {
    const issueDate = todayIsoDate();
    const [rawBatches, invoices, pendingCustomers] = await Promise.all([
      repo.listBatches(),
      repo.listAllInvoices(),
      repo.listPendingCustomers(issueDate),
    ]);

    const byPeriod = new Map<string, GlobalInvoiceRecord[]>();
    for (const inv of invoices) {
      if (!inv.periodId) continue;
      const list = byPeriod.get(inv.periodId);
      if (list) list.push(inv);
      else byPeriod.set(inv.periodId, [inv]);
    }

    const batches = rawBatches.map((batch) =>
      summarizeBatch(batch, byPeriod.get(batch.id) ?? []),
    );
    const summary = buildGlobalSummary(batches, invoices, pendingCustomers);

    return c.json({ batches, invoices, summary });
  });

  router.get("/global/preview", zValidator("query", previewQuerySchema), async (c) => {
    const query = c.req.valid("query");
    const issueDate = query.issueDate ?? todayIsoDate();
    const dueDate = addDaysIsoDate(issueDate, 7);
    const candidates = await repo.listPendingCustomers(issueDate);

    let itemsCount = 0;
    let totalCents = 0;
    const customers: GlobalPreviewCustomer[] = candidates.map((candidate) => {
      const { preview } = computeCustomerSlice(candidate, issueDate, dueDate, null);
      itemsCount += preview.itemsCount;
      totalCents += toCents(preview.total);
      return preview;
    });

    const suggestedName = await resolveUniqueBatchName(repo, defaultBatchNameForDate(issueDate));

    return c.json({
      issueDate,
      dueDate,
      suggestedName,
      customers,
      summary: {
        customersCount: customers.length,
        itemsCount,
        total: (totalCents / 100).toFixed(2),
      },
    });
  });

  router.post(
    "/global/generate",
    zValidator("json", generateGlobalBatchSchema),
    async (c) => {
      const body = c.req.valid("json");
      const issueDate = body.issueDate ?? todayIsoDate();
      const dueDate = body.dueDate ?? addDaysIsoDate(issueDate, 7);

      const candidates = await repo.listPendingCustomers(issueDate);
      const selectedSet =
        body.customerIds && body.customerIds.length > 0 ? new Set(body.customerIds) : null;
      const filtered = selectedSet
        ? candidates.filter((cand) => selectedSet.has(cand.customerId))
        : candidates;

      if (filtered.length === 0) {
        return c.json(
          { error: "No hay compras pendientes de facturar para los clientes seleccionados" },
          400,
        );
      }

      let batchName: string;
      if (body.name) {
        const existing = await repo.findBatchByName(body.name);
        if (existing) {
          return c.json({ error: "Ya existe un corte con ese nombre" }, 409);
        }
        batchName = body.name;
      } else {
        batchName = await resolveUniqueBatchName(repo, defaultBatchNameForDate(issueDate));
      }

      const specs = filtered.map(
        (cand) => computeCustomerSlice(cand, issueDate, dueDate, body.notes ?? null).spec,
      );

      let earliestStart: string | null = null;
      for (const spec of specs) {
        if (spec.periodStart && (!earliestStart || spec.periodStart < earliestStart)) {
          earliestStart = spec.periodStart;
        }
      }

      const user = c.get("user");
      const { batch: createdBatch, invoices } = await repo.createGlobalBatch({
        name: batchName,
        startDate: earliestStart,
        endDate: issueDate,
        issueDate,
        dueDate,
        createdById: user?.id ?? null,
        invoices: specs,
      });

      try {
        const pdfBytes = await renderBatchPdf(invoices.map(toPdfData));
        const key = batchPdfKey(createdBatch.id);
        await storage.upload(key, pdfBytes);
        await repo.updateBatchPdfKey(createdBatch.id, key);
        createdBatch.pdfKey = key;
      } catch (error) {
        console.error("No se pudo subir el PDF del lote global a R2:", error);
      }

      const batch = summarizeBatch(createdBatch, invoices);
      return c.json({ batch, invoices }, 201);
    },
  );

  router.get("/batches/:id/pdf", zValidator("param", uuidParamSchema), async (c) => {
    const { id } = c.req.valid("param");
    const batch = await repo.findBatch(id);
    if (!batch) {
      return c.json({ error: "Lote de facturación no encontrado" }, 404);
    }

    const forceRefresh = c.req.query("refresh") === "1";
    const safeFileName = batch.name.replace(/[^a-zA-Z0-9_-]+/g, "-").replace(/^-|-$/g, "");
    const downloadName = safeFileName || `Lote-${batch.id.slice(0, 8)}`;
    const headersBase = {
      "Content-Type": "application/pdf",
      "Content-Disposition": `attachment; filename="Facturas-${downloadName}.pdf"`,
    };

    if (!forceRefresh && batch.pdfKey) {
      try {
        const cached = await storage.download(batch.pdfKey);
        if (cached) {
          return c.body(new Uint8Array(cached), 200, {
            ...headersBase,
            "X-PDF-Cache": "HIT",
          });
        }
      } catch (error) {
        console.error("Error descargando PDF del lote desde R2:", error);
      }
    }

    const invoices = await repo.listInvoicesByBatch(id);
    const active = invoices.filter((inv) => inv.status !== "cancelled");
    if (active.length === 0) {
      return c.json({ error: "Este lote no contiene facturas activas" }, 400);
    }

    const pdfBytes = await renderBatchPdf(active.map(toPdfData));
    const key = batch.pdfKey ?? batchPdfKey(batch.id);
    try {
      await storage.upload(key, pdfBytes);
      if (batch.pdfKey !== key) {
        await repo.updateBatchPdfKey(batch.id, key);
      }
    } catch (error) {
      console.error("Error guardando PDF del lote en R2:", error);
    }

    return c.body(new Uint8Array(pdfBytes), 200, {
      ...headersBase,
      "X-PDF-Cache": "MISS",
    });
  });

  return router;
}

export const globalInvoiceRoutes = createGlobalInvoiceRoutes();
