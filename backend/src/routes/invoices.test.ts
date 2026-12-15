import { describe, expect, test } from "bun:test";
import type { MiddlewareHandler } from "hono";
import type { InvoicePdfData } from "../lib/invoice-pdf";
import type { InvoicePdfStorage } from "../lib/r2";
import type { AuthVariables } from "../middleware/session";
import { computeInvoicePaymentState, toCents } from "./customer-billing";
import {
  createGlobalInvoiceRoutes,
  type CreateGlobalBatchInput,
  type GlobalInvoiceBatch,
  type GlobalInvoiceRecord,
  type GlobalInvoicesRepo,
  type GlobalInvoicesSummary,
  type GlobalPreviewCustomer,
  type PendingCustomerCandidate,
  type RawBatchRow,
} from "./invoices";

const allowAuth: MiddlewareHandler<{ Variables: AuthVariables }> = async (c, next) => {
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

const C1 = "01940000-0000-7000-8000-000000000101";
const C2 = "01940000-0000-7000-8000-000000000102";

function makeUuid(seq: number): string {
  return `01940000-0000-7000-8000-${String(seq).padStart(12, "0")}`;
}

function createInMemoryStorage(): InvoicePdfStorage & { objects: Map<string, Uint8Array> } {
  const objects = new Map<string, Uint8Array>();
  return {
    objects,
    async upload(key, bytes) {
      objects.set(key, new Uint8Array(bytes));
    },
    async download(key) {
      const found = objects.get(key);
      return found ? new Uint8Array(found) : null;
    },
    async delete(key) {
      objects.delete(key);
    },
  };
}

function createInMemoryGlobalRepo(): {
  repo: GlobalInvoicesRepo;
  batches: RawBatchRow[];
  invoices: GlobalInvoiceRecord[];
} {
  const batches: RawBatchRow[] = [];
  const invoices: GlobalInvoiceRecord[] = [];
  const invoicedItemIds = new Set<string>();
  let seq = 1;
  let nextInvoiceNumber = 300;

  const candidates: PendingCustomerCandidate[] = [
    {
      customerId: C1,
      customerName: "Lianeth Segura",
      customerPhone: "70000001",
      customerAddress: "Cartago",
      defaultShipping: "1500.00",
      lastInvoiceIssueDate: "2026-12-01",
      purchases: [
        {
          id: makeUuid(10),
          purchasedAt: "2026-12-10",
          quantity: 2,
          description: "Blusa Dama Roja",
          productCode: "2922",
          variantLabel: "Talla M",
          note: null,
          unitPrice: "7000.00",
          lineTotal: "14000.00",
          paidAmount: "2000.00",
        },
      ],
    },
    {
      customerId: C2,
      customerName: "Katherine Ramírez",
      customerPhone: "70000002",
      customerAddress: "San José",
      defaultShipping: "2000.00",
      lastInvoiceIssueDate: null,
      purchases: [
        {
          id: makeUuid(11),
          purchasedAt: "2026-12-11",
          quantity: 1,
          description: "Jogger Negro",
          productCode: "XRP007",
          variantLabel: "Talla S",
          note: null,
          unitPrice: "12000.00",
          lineTotal: "12000.00",
          paidAmount: "0.00",
        },
      ],
    },
  ];

  const repo: GlobalInvoicesRepo = {
    async listBatches() {
      return [...batches];
    },
    async findBatch(id) {
      return batches.find((b) => b.id === id) ?? null;
    },
    async findBatchByName(name) {
      return batches.find((b) => b.name === name) ?? null;
    },
    async listAllInvoices() {
      return [...invoices];
    },
    async listInvoicesByBatch(periodId) {
      return invoices
        .filter((i) => i.periodId === periodId)
        .sort((a, b) => a.invoiceNumber - b.invoiceNumber);
    },
    async listPendingCustomers(issueDate) {
      return candidates
        .map((c) => ({
          ...c,
          purchases: c.purchases.filter(
            (p) => !invoicedItemIds.has(p.id) && p.purchasedAt <= issueDate,
          ),
        }))
        .filter((c) => c.purchases.length > 0);
    },
    async createGlobalBatch(data: CreateGlobalBatchInput) {
      const batch: RawBatchRow = {
        id: makeUuid(seq++),
        name: data.name,
        startDate: data.startDate,
        endDate: data.endDate,
        defaultIssueDate: data.issueDate,
        defaultDueDate: data.dueDate,
        pdfKey: null,
        isClosed: false,
        createdAt: new Date(),
      };
      batches.unshift(batch);

      const createdInvoices: GlobalInvoiceRecord[] = [];
      for (const spec of data.invoices) {
        const cand = candidates.find((c) => c.customerId === spec.customerId)!;
        const invId = makeUuid(seq++);
        const invNum = nextInvoiceNumber++;
        const items = spec.itemIds.map((itemId, idx) => {
          invoicedItemIds.add(itemId);
          const src = cand.purchases.find((p) => p.id === itemId)!;
          return {
            id: src.id,
            customerId: cand.customerId,
            invoiceId: invId,
            invoiceNumber: invNum,
            invoiceStatus: spec.status,
            productId: null,
            purchasedAt: src.purchasedAt,
            position: idx,
            quantity: src.quantity,
            description: src.description,
            productCode: src.productCode,
            variantLabel: src.variantLabel,
            note: src.note,
            unitPrice: src.unitPrice,
            lineTotal: src.lineTotal,
            isDelivered: false,
            deliveredAt: null,
            paidAmount: src.paidAmount,
            remainingAmount: (
              (toCents(src.lineTotal) - toCents(src.paidAmount)) /
              100
            ).toFixed(2),
            paymentStatus: (toCents(src.paidAmount) > 0 ? "partial" : "pending") as
              | "pending"
              | "partial",
            createdAt: new Date(),
          };
        });
        const payments =
          toCents(spec.prepaidAmount) > 0
            ? [
                {
                  id: makeUuid(seq++),
                  invoiceId: invId,
                  recordedById: data.createdById,
                  amount: spec.prepaidAmount,
                  method: "other" as const,
                  reference: null,
                  paidAt: new Date(),
                  notes: "Abonos previos en compras",
                },
              ]
            : [];
        const payState = computeInvoicePaymentState(spec.total, payments);
        const record: GlobalInvoiceRecord = {
          id: invId,
          invoiceNumber: invNum,
          customerId: cand.customerId,
          customerName: cand.customerName,
          customerPhone: cand.customerPhone,
          customerAddress: cand.customerAddress,
          periodId: batch.id,
          periodName: batch.name,
          periodStart: spec.periodStart,
          issueDate: spec.issueDate,
          dueDate: spec.dueDate,
          status: spec.status,
          subtotal: spec.subtotal,
          shippingCost: spec.shippingCost,
          discount: spec.discount,
          total: spec.total,
          paidAmount: payState.paidAmount,
          remainingAmount: payState.remainingAmount,
          itemsCount: items.reduce((acc, it) => acc + it.quantity, 0),
          pdfKey: null,
          notes: spec.notes,
          items,
          payments,
          createdAt: new Date(),
        };
        invoices.unshift(record);
        createdInvoices.push(record);
      }

      return { batch, invoices: createdInvoices };
    },
    async updateBatchPdfKey(batchId, pdfKey) {
      const b = batches.find((row) => row.id === batchId);
      if (b) b.pdfKey = pdfKey;
    },
  };

  return { repo, batches, invoices };
}

describe("global /invoices routes", () => {
  test("previews pending customers, generates selective global 2x2 batch, and caches batch PDF in R2", async () => {
    const { repo } = createInMemoryGlobalRepo();
    const storage = createInMemoryStorage();
    let pdfRenderCount = 0;

    const app = createGlobalInvoiceRoutes({
      repo,
      requireAuth: allowAuth,
      storage,
      generateBatchPdf: async (items: InvoicePdfData[]) => {
        pdfRenderCount += 1;
        return new TextEncoder().encode(
          `%PDF-1.7 BATCH COUNT=${items.length} NUMS=${items.map((i) => i.invoiceNumber).join(",")} CALL=${pdfRenderCount}`,
        );
      },
    });

    const previewRes = await app.request("/global/preview?issueDate=2026-12-14");
    expect(previewRes.status).toBe(200);
    const previewJson = (await previewRes.json()) as {
      suggestedName: string;
      customers: GlobalPreviewCustomer[];
      summary: { customersCount: number; itemsCount: number; total: string };
    };
    expect(previewJson.customers.length).toBe(2);
    expect(previewJson.summary.customersCount).toBe(2);
    expect(previewJson.summary.itemsCount).toBe(3);
    expect(previewJson.summary.total).toBe("29500.00");

    const genRes = await app.request("/global/generate", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        name: "Corte Navideño",
        issueDate: "2026-12-14",
        dueDate: "2026-12-21",
        customerIds: [C1],
      }),
    });
    expect(genRes.status).toBe(201);
    const genJson = (await genRes.json()) as {
      batch: GlobalInvoiceBatch;
      invoices: GlobalInvoiceRecord[];
    };
    expect(genJson.batch.name).toBe("Corte Navideño");
    expect(genJson.batch.invoicesCount).toBe(1);
    expect(genJson.batch.pdfKey).toBe(`invoices/batches/lote-${genJson.batch.id}.pdf`);
    expect(genJson.invoices[0]?.paidAmount).toBe("2000.00");
    expect(genJson.invoices[0]?.remainingAmount).toBe("13500.00");
    expect(pdfRenderCount).toBe(1);
    expect(storage.objects.has(genJson.batch.pdfKey!)).toBe(true);

    const hitRes = await app.request(`/batches/${genJson.batch.id}/pdf`);
    expect(hitRes.status).toBe(200);
    expect(hitRes.headers.get("content-type")).toBe("application/pdf");
    expect(hitRes.headers.get("x-pdf-cache")).toBe("HIT");
    expect(pdfRenderCount).toBe(1);

    const refreshRes = await app.request(`/batches/${genJson.batch.id}/pdf?refresh=1`);
    expect(refreshRes.status).toBe(200);
    expect(refreshRes.headers.get("x-pdf-cache")).toBe("MISS");
    expect(pdfRenderCount).toBe(2);

    storage.objects.delete(genJson.batch.pdfKey!);
    const missRes = await app.request(`/batches/${genJson.batch.id}/pdf`);
    expect(missRes.status).toBe(200);
    expect(missRes.headers.get("x-pdf-cache")).toBe("MISS");
    expect(pdfRenderCount).toBe(3);
    expect(storage.objects.has(genJson.batch.pdfKey!)).toBe(true);

    const globalRes = await app.request("/global");
    expect(globalRes.status).toBe(200);
    const globalJson = (await globalRes.json()) as {
      batches: GlobalInvoiceBatch[];
      invoices: GlobalInvoiceRecord[];
      summary: GlobalInvoicesSummary;
    };
    expect(globalJson.batches.length).toBe(1);
    expect(globalJson.invoices.length).toBe(1);
    expect(globalJson.summary.pendingCustomersCount).toBe(1);
    expect(globalJson.summary.pendingTotal).toBe("14000.00");
  });
});
