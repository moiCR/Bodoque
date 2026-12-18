import { describe, expect, test } from "bun:test";
import type { MiddlewareHandler } from "hono";
import type { InvoicePdfData } from "../lib/invoice-pdf";
import type { InvoicePdfStorage } from "../lib/r2";
import type { AuthVariables } from "../middleware/session";
import {
  computeInvoicePaymentState,
  createCustomerBillingRoutes,
  enrichPurchasePayment,
  toCents,
  type ApplyPurchasePaymentInput,
  type BillingCustomerInfo,
  type CreateGeneratedInvoiceInput,
  type CreatePaymentInput,
  type CreatePurchaseInput,
  type CustomerBillingRepo,
  type CustomerInvoiceRecord,
  type InvoiceStatusValue,
  type PaymentRecord,
  type PurchaseRecord,
} from "./customer-billing";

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

const CUSTOMER_ID = "01940000-0000-7000-8000-000000000099";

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

function createInMemoryBillingRepo(): CustomerBillingRepo {
  const customer: BillingCustomerInfo = {
    id: CUSTOMER_ID,
    name: "Moisés Marenco",
    phone: "72799671",
    address: "Cartago, El Guarco",
    defaultShipping: "1500.00",
  };
  const purchases: PurchaseRecord[] = [];
  const invoices: CustomerInvoiceRecord[] = [];
  const payments: PaymentRecord[] = [];
  let seq = 1;
  let invNum = 100;

  return {
    async findCustomer(id) {
      return id === customer.id ? customer : null;
    },
    async listPurchases(customerId) {
      return purchases
        .filter((p) => p.customerId === customerId)
        .map((p) => {
          const inv = p.invoiceId ? invoices.find((i) => i.id === p.invoiceId) : undefined;
          return {
            ...p,
            invoiceNumber: inv?.invoiceNumber ?? null,
            invoiceStatus: inv?.status ?? null,
          };
        });
    },
    async findPurchase(customerId, purchaseId) {
      return purchases.find((p) => p.customerId === customerId && p.id === purchaseId) ?? null;
    },
    async createPurchase(data: CreatePurchaseInput) {
      const record: PurchaseRecord = {
        id: makeUuid(seq++),
        customerId: data.customerId,
        invoiceId: null,
        invoiceNumber: null,
        invoiceStatus: null,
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
        isDelivered: false,
        deliveredAt: null,
        ...enrichPurchasePayment(data.lineTotal, "0.00"),
        createdAt: new Date(),
      };
      purchases.push(record);
      return record;
    },
    async updatePurchaseDelivered(customerId, purchaseId, isDelivered) {
      const item = purchases.find((p) => p.customerId === customerId && p.id === purchaseId);
      if (!item) return null;
      item.isDelivered = isDelivered;
      item.deliveredAt = isDelivered ? (item.deliveredAt ?? new Date()) : null;
      return { ...item };
    },
    async applyPurchasePayment(customerId, purchaseId, data: ApplyPurchasePaymentInput) {
      const item = purchases.find((p) => p.customerId === customerId && p.id === purchaseId);
      if (!item) return null;

      const totalCents = Math.max(0, toCents(item.lineTotal));
      const currentPaidCents = Math.min(totalCents, Math.max(0, toCents(item.paidAmount)));
      const remainingCents = Math.max(0, totalCents - currentPaidCents);
      const deltaCents = data.markFull
        ? remainingCents
        : Math.min(remainingCents, Math.max(0, toCents(data.amount)));

      if (deltaCents > 0) {
        const nextPaidStr = ((currentPaidCents + deltaCents) / 100).toFixed(2);
        const enriched = enrichPurchasePayment(item.lineTotal, nextPaidStr);
        item.paidAmount = enriched.paidAmount;
        item.remainingAmount = enriched.remainingAmount;
        item.paymentStatus = enriched.paymentStatus;

        const deltaStr = (deltaCents / 100).toFixed(2);
        if (item.invoiceId) {
          const inv = invoices.find((i) => i.customerId === customerId && i.id === item.invoiceId);
          if (inv && inv.status !== "cancelled") {
            const nextState = computeInvoicePaymentState(inv.total, [
              ...inv.payments,
              { amount: deltaStr },
            ]);
            await this.recordPayment(
              customerId,
              {
                invoiceId: inv.id,
                invoiceItemId: purchaseId,
                recordedById: data.recordedById,
                amount: deltaStr,
                method: data.method,
                reference: data.reference,
                notes: data.notes ?? `Abono compra: ${item.description}`,
              },
              nextState.status,
            );
          }
        } else {
          payments.push({
            id: makeUuid(seq++),
            invoiceId: null,
            customerId,
            invoiceItemId: purchaseId,
            recordedById: data.recordedById,
            amount: deltaStr,
            method: data.method,
            reference: data.reference,
            paidAt: new Date(),
            notes: data.notes ?? `Abono compra: ${item.description}`,
          });
        }
      }
      return { ...item };
    },
    async deletePurchase(purchaseId) {
      for (let i = payments.length - 1; i >= 0; i -= 1) {
        if (payments[i]?.invoiceItemId === purchaseId && payments[i]?.invoiceId === null) {
          payments.splice(i, 1);
        }
      }
      const idx = purchases.findIndex((p) => p.id === purchaseId);
      if (idx !== -1) purchases.splice(idx, 1);
    },
    async listInvoices(customerId) {
      return invoices.filter((i) => i.customerId === customerId);
    },
    async findInvoice(customerId, invoiceId) {
      return invoices.find((i) => i.customerId === customerId && i.id === invoiceId) ?? null;
    },
    async createGeneratedInvoice(data: CreateGeneratedInvoiceInput) {
      const id = makeUuid(seq++);
      const invoiceNumber = invNum++;
      const linked: PurchaseRecord[] = [];
      let itemsCount = 0;

      for (let pos = 0; pos < data.itemIds.length; pos += 1) {
        const item = purchases.find((p) => p.id === data.itemIds[pos]);
        if (item) {
          item.invoiceId = id;
          item.invoiceNumber = invoiceNumber;
          item.invoiceStatus = data.status;
          item.position = pos;
          itemsCount += item.quantity;
          linked.push({ ...item });
        }
      }

      const initialPayments: PaymentRecord[] = [];
      let linkedPrepaidCents = 0;
      for (const itemId of data.itemIds) {
        for (const p of payments) {
          if (p.invoiceItemId === itemId && p.invoiceId === null) {
            p.invoiceId = id;
            p.customerId = data.customerId;
            linkedPrepaidCents += Math.max(0, toCents(p.amount));
            initialPayments.push(p);
          }
        }
      }
      const residualPrepaidCents = toCents(data.prepaidAmount) - linkedPrepaidCents;
      if (residualPrepaidCents > 0) {
        const fallback: PaymentRecord = {
          id: makeUuid(seq++),
          invoiceId: id,
          customerId: data.customerId,
          invoiceItemId: null,
          recordedById: data.createdById,
          amount: (residualPrepaidCents / 100).toFixed(2),
          method: "other",
          reference: null,
          paidAt: new Date(),
          notes: "Abonos previos en compras",
        };
        payments.push(fallback);
        initialPayments.push(fallback);
      }
      const payState = computeInvoicePaymentState(data.total, initialPayments);

      const invoice: CustomerInvoiceRecord = {
        id,
        invoiceNumber,
        customerId: data.customerId,
        periodStart: data.periodStart,
        issueDate: data.issueDate,
        dueDate: data.dueDate,
        status: data.status,
        subtotal: data.subtotal,
        shippingCost: data.shippingCost,
        discount: data.discount,
        total: data.total,
        paidAmount: payState.paidAmount,
        remainingAmount: payState.remainingAmount,
        itemsCount,
        pdfKey: null,
        notes: data.notes,
        items: linked,
        payments: initialPayments,
        createdAt: new Date(),
      };
      invoices.unshift(invoice);
      return invoice;
    },
    async updateInvoicePdfKey(invoiceId, pdfKey) {
      const invoice = invoices.find((i) => i.id === invoiceId);
      if (invoice) {
        invoice.pdfKey = pdfKey;
      }
    },
    async recordPayment(customerId, paymentInput: CreatePaymentInput, nextStatus: InvoiceStatusValue) {
      const invoice = invoices.find(
        (i) => i.customerId === customerId && i.id === paymentInput.invoiceId,
      );
      if (!invoice) return null;

      const payment: PaymentRecord = {
        id: makeUuid(seq++),
        invoiceId: paymentInput.invoiceId,
        customerId,
        invoiceItemId: paymentInput.invoiceItemId ?? null,
        recordedById: paymentInput.recordedById,
        amount: paymentInput.amount,
        method: paymentInput.method,
        reference: paymentInput.reference,
        paidAt: new Date(),
        notes: paymentInput.notes,
      };
      payments.push(payment);
      invoice.payments.unshift(payment);
      const state = computeInvoicePaymentState(invoice.total, invoice.payments);
      invoice.paidAmount = state.paidAmount;
      invoice.remainingAmount = state.remainingAmount;
      invoice.status = nextStatus;
      invoice.pdfKey = null;
      for (const item of invoice.items) {
        item.invoiceStatus = nextStatus;
      }
      return { invoice, payment };
    },
  };
}

describe("customer-billing routes", () => {
  test("tracks purchases, auto-generates ranged invoices, caches PDFs in R2, and invalidates on payment", async () => {
    const storage = createInMemoryStorage();
    let renderCount = 0;
    const app = createCustomerBillingRoutes({
      repo: createInMemoryBillingRepo(),
      requireAuth: allowAuth,
      storage,
      generatePdf: async (data: InvoicePdfData) => {
        renderCount += 1;
        return new TextEncoder().encode(
          `%PDF-1.7 FACTURA #${data.invoiceNumber} PAID=${data.paidAmount} CALL=${renderCount}`,
        );
      },
    });

    const p1Res = await app.request(`/${CUSTOMER_ID}/purchases`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        description: "Camiseta Bodoque",
        quantity: 2,
        unitPrice: "5000.00",
        purchasedAt: "2026-12-01",
      }),
    });
    expect(p1Res.status).toBe(201);
    const { purchase: p1 } = (await p1Res.json()) as { purchase: PurchaseRecord };
    expect(p1.lineTotal).toBe("10000.00");

    const pTempRes = await app.request(`/${CUSTOMER_ID}/purchases`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        description: "Temporal",
        quantity: 1,
        unitPrice: "1000.00",
        purchasedAt: "2026-12-02",
      }),
    });
    const { purchase: pTemp } = (await pTempRes.json()) as { purchase: PurchaseRecord };
    const delTemp = await app.request(`/${CUSTOMER_ID}/purchases/${pTemp.id}`, {
      method: "DELETE",
    });
    expect(delTemp.status).toBe(200);

    const inv1Res = await app.request(`/${CUSTOMER_ID}/invoices/generate`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ issueDate: "2026-12-05" }),
    });
    expect(inv1Res.status).toBe(201);
    const { invoice: inv1 } = (await inv1Res.json()) as { invoice: CustomerInvoiceRecord };
    expect(inv1.periodStart).toBe("2026-12-01");
    expect(inv1.total).toBe("11500.00");
    expect(inv1.itemsCount).toBe(2);
    expect(inv1.pdfKey).toBe(`invoices/${CUSTOMER_ID}/factura-${inv1.invoiceNumber}.pdf`);
    expect(storage.objects.has(inv1.pdfKey!)).toBe(true);
    expect(renderCount).toBe(1);

    const cachedPdfRes = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/pdf`);
    expect(cachedPdfRes.status).toBe(200);
    expect(cachedPdfRes.headers.get("content-type")).toBe("application/pdf");
    expect(cachedPdfRes.headers.get("x-pdf-cache")).toBe("HIT");
    expect(renderCount).toBe(1);
    expect(await cachedPdfRes.text()).toContain("PAID=0.00");

    const delInvoiced = await app.request(`/${CUSTOMER_ID}/purchases/${p1.id}`, {
      method: "DELETE",
    });
    expect(delInvoiced.status).toBe(409);

    const pay1Res = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/payments`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ amount: "4000.00", method: "sinpe", reference: "SINPE-1" }),
    });
    expect(pay1Res.status).toBe(201);
    const pay1Json = (await pay1Res.json()) as { invoice: CustomerInvoiceRecord };
    expect(pay1Json.invoice.status).toBe("partial");
    expect(pay1Json.invoice.remainingAmount).toBe("7500.00");

    const pay2Res = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/payments`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ amount: "7500.00", method: "transfer" }),
    });
    expect(pay2Res.status).toBe(201);
    const pay2Json = (await pay2Res.json()) as { invoice: CustomerInvoiceRecord };
    expect(pay2Json.invoice.status).toBe("paid");
    expect(pay2Json.invoice.remainingAmount).toBe("0.00");

    await app.request(`/${CUSTOMER_ID}/purchases`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        description: "Gorra Bodoque",
        quantity: 1,
        unitPrice: "6000.00",
        purchasedAt: "2026-12-10",
      }),
    });

    const inv2Res = await app.request(`/${CUSTOMER_ID}/invoices/generate`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ issueDate: "2026-12-14" }),
    });
    expect(inv2Res.status).toBe(201);
    const { invoice: inv2 } = (await inv2Res.json()) as { invoice: CustomerInvoiceRecord };
    expect(inv2.periodStart).toBe("2026-12-05");
    expect(inv2.itemsCount).toBe(1);

    const listRes = await app.request(`/${CUSTOMER_ID}/invoices`);
    const listJson = (await listRes.json()) as {
      invoices: CustomerInvoiceRecord[];
      summary: { paidCount: number; pendingCount: number; lastInvoiceIssueDate: string };
    };
    expect(listJson.summary.paidCount).toBe(1);
    expect(listJson.summary.pendingCount).toBe(1);
    expect(listJson.summary.lastInvoiceIssueDate).toBe("2026-12-14");

    const pdfRes = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/pdf`);
    expect(pdfRes.status).toBe(200);
    expect(pdfRes.headers.get("content-type")).toBe("application/pdf");
    expect(pdfRes.headers.get("x-pdf-cache")).toBe("MISS");
    expect(renderCount).toBe(3);
    const regeneratedBody = await pdfRes.text();
    expect(regeneratedBody).toContain(`FACTURA #${inv1.invoiceNumber}`);
    expect(regeneratedBody).toContain("PAID=11500.00");

    const hitAfterPayRes = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/pdf`);
    expect(hitAfterPayRes.status).toBe(200);
    expect(hitAfterPayRes.headers.get("x-pdf-cache")).toBe("HIT");
    expect(renderCount).toBe(3);

    const refreshRes = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/pdf?refresh=1`);
    expect(refreshRes.status).toBe(200);
    expect(refreshRes.headers.get("x-pdf-cache")).toBe("MISS");
    expect(renderCount).toBe(4);

    storage.objects.delete(inv1.pdfKey!);
    const missingObjRes = await app.request(`/${CUSTOMER_ID}/invoices/${inv1.id}/pdf`);
    expect(missingObjRes.status).toBe(200);
    expect(missingObjRes.headers.get("x-pdf-cache")).toBe("MISS");
    expect(renderCount).toBe(5);
    expect(storage.objects.has(inv1.pdfKey!)).toBe(true);
  });

  test("toggles delivery, applies purchase abonos and markFull, and carries abonos to invoices", async () => {
    const app = createCustomerBillingRoutes({
      repo: createInMemoryBillingRepo(),
      requireAuth: allowAuth,
      storage: createInMemoryStorage(),
    });

    const createRes = await app.request(`/${CUSTOMER_ID}/purchases`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        description: "Sudadera Bodoque",
        quantity: 1,
        unitPrice: "10000.00",
        purchasedAt: "2026-12-12",
      }),
    });
    expect(createRes.status).toBe(201);
    const { purchase: created } = (await createRes.json()) as { purchase: PurchaseRecord };
    expect(created.isDelivered).toBe(false);
    expect(created.paymentStatus).toBe("pending");
    expect(created.remainingAmount).toBe("10000.00");

    const delivRes = await app.request(`/${CUSTOMER_ID}/purchases/${created.id}`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ isDelivered: true }),
    });
    expect(delivRes.status).toBe(200);
    const { purchase: delivered } = (await delivRes.json()) as { purchase: PurchaseRecord };
    expect(delivered.isDelivered).toBe(true);
    expect(delivered.deliveredAt).not.toBeNull();

    const abonoRes = await app.request(`/${CUSTOMER_ID}/purchases/${created.id}/pay`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ amount: "3000.00", method: "sinpe" }),
    });
    expect(abonoRes.status).toBe(200);
    const { purchase: partial } = (await abonoRes.json()) as { purchase: PurchaseRecord };
    expect(partial.paidAmount).toBe("3000.00");
    expect(partial.remainingAmount).toBe("7000.00");
    expect(partial.paymentStatus).toBe("partial");

    const invRes = await app.request(`/${CUSTOMER_ID}/invoices/generate`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ issueDate: "2026-12-14" }),
    });
    expect(invRes.status).toBe(201);
    const { invoice } = (await invRes.json()) as { invoice: CustomerInvoiceRecord };
    expect(invoice.total).toBe("11500.00");
    expect(invoice.paidAmount).toBe("3000.00");
    expect(invoice.remainingAmount).toBe("8500.00");
    expect(invoice.status).toBe("partial");
    expect(invoice.payments).toHaveLength(1);
    expect(invoice.payments[0]?.method).toBe("sinpe");
    expect(invoice.payments[0]?.invoiceItemId).toBe(created.id);

    const fullRes = await app.request(`/${CUSTOMER_ID}/purchases/${created.id}/pay`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ markFull: true, method: "cash" }),
    });
    expect(fullRes.status).toBe(200);
    const { purchase: paid } = (await fullRes.json()) as { purchase: PurchaseRecord };
    expect(paid.paymentStatus).toBe("paid");
    expect(paid.remainingAmount).toBe("0.00");

    const invListRes = await app.request(`/${CUSTOMER_ID}/invoices`);
    const invListJson = (await invListRes.json()) as { invoices: CustomerInvoiceRecord[] };
    expect(invListJson.invoices[0]?.paidAmount).toBe("10000.00");
    expect(invListJson.invoices[0]?.remainingAmount).toBe("1500.00");
  });
});
