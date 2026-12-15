import { describe, expect, test } from "bun:test";
import type { MiddlewareHandler } from "hono";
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

        if (item.invoiceId) {
          const inv = invoices.find((i) => i.customerId === customerId && i.id === item.invoiceId);
          if (inv && inv.status !== "cancelled") {
            const deltaStr = (deltaCents / 100).toFixed(2);
            const nextState = computeInvoicePaymentState(inv.total, [
              ...inv.payments,
              { amount: deltaStr },
            ]);
            await this.recordPayment(
              customerId,
              {
                invoiceId: inv.id,
                recordedById: data.recordedById,
                amount: deltaStr,
                method: data.method,
                reference: data.reference,
                notes: data.notes ?? `Abono compra: ${item.description}`,
              },
              nextState.status,
            );
          }
        }
      }
      return { ...item };
    },
    async deletePurchase(purchaseId) {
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
      if (toCents(data.prepaidAmount) > 0) {
        initialPayments.push({
          id: makeUuid(seq++),
          invoiceId: id,
          recordedById: data.createdById,
          amount: data.prepaidAmount,
          method: "other",
          reference: null,
          paidAt: new Date(),
          notes: "Abonos previos en compras",
        });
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
        notes: data.notes,
        items: linked,
        payments: initialPayments,
        createdAt: new Date(),
      };
      invoices.unshift(invoice);
      return invoice;
    },
    async recordPayment(customerId, paymentInput: CreatePaymentInput, nextStatus: InvoiceStatusValue) {
      const invoice = invoices.find(
        (i) => i.customerId === customerId && i.id === paymentInput.invoiceId,
      );
      if (!invoice) return null;

      const payment: PaymentRecord = {
        id: makeUuid(seq++),
        invoiceId: paymentInput.invoiceId,
        recordedById: paymentInput.recordedById,
        amount: paymentInput.amount,
        method: paymentInput.method,
        reference: paymentInput.reference,
        paidAt: new Date(),
        notes: paymentInput.notes,
      };
      invoice.payments.unshift(payment);
      const state = computeInvoicePaymentState(invoice.total, invoice.payments);
      invoice.paidAmount = state.paidAmount;
      invoice.remainingAmount = state.remainingAmount;
      invoice.status = nextStatus;
      for (const item of invoice.items) {
        item.invoiceStatus = nextStatus;
      }
      return { invoice, payment };
    },
  };
}

describe("customer-billing routes", () => {
  test("tracks purchases, auto-generates ranged invoices, and updates abonos/paid state", async () => {
    const app = createCustomerBillingRoutes({
      repo: createInMemoryBillingRepo(),
      requireAuth: allowAuth,
      renderPdf: async (html) => Buffer.from(html, "utf8"),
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
    const htmlBody = await pdfRes.text();
    expect(htmlBody).toContain(`Factura #${inv1.invoiceNumber}`);
  });

  test("toggles delivery, applies purchase abonos and markFull, and carries abonos to invoices", async () => {
    const app = createCustomerBillingRoutes({
      repo: createInMemoryBillingRepo(),
      requireAuth: allowAuth,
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
