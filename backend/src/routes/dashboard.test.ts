import { describe, expect, test } from "bun:test";
import type { MiddlewareHandler } from "hono";
import type { AuthVariables } from "../middleware/session";
import {
  createDashboardRoutes,
  mapDashboardInvoice,
  mapDashboardPayment,
  mapDashboardPurchase,
  type DashboardRepo,
  type DashboardResponse,
} from "./dashboard";

const allowAuth: MiddlewareHandler<{ Variables: AuthVariables }> = async (c, next) => {
  c.set("user", {
    id: "00000000-0000-7000-8000-000000000001",
    email: "admin@bodoque.cr",
    username: "admin",
    name: "Admin",
    lastname: null,
    role: "admin",
  });
  await next();
};

const rejectAuth: MiddlewareHandler<{ Variables: AuthVariables }> = async (c) => {
  return c.json({ error: "No autorizado" }, 401);
};

describe("dashboard routes", () => {
  test("requires authentication", async () => {
    const repo: DashboardRepo = {
      async getDashboard() {
        return {
          recentPurchases: [],
          completedOrders: [],
          recentInvoices: [],
          recentPayments: [],
        };
      },
    };
    const app = createDashboardRoutes(repo, rejectAuth);
    const res = await app.request("/");
    expect(res.status).toBe(401);
  });

  test("returns all 4 recent lists in a single response", async () => {
    let requestedLimit = 0;
    const expected: DashboardResponse = {
      recentPurchases: [
        mapDashboardPurchase({
          id: "00000000-0000-7000-8000-000000000101",
          customerId: "00000000-0000-7000-8000-000000000201",
          customer: { id: "00000000-0000-7000-8000-000000000201", name: "Ana Pérez" },
          invoice: { id: "00000000-0000-7000-8000-000000000301", invoiceNumber: 42 },
          description: "Bolso negro",
          productCode: "B-01",
          variantLabel: "Negro",
          quantity: 2,
          lineTotal: "12000.00",
          paidAmount: "4000.00",
          isDelivered: false,
          purchasedAt: "2026-12-15",
          deliveredAt: null,
        }),
      ],
      completedOrders: [
        mapDashboardPurchase({
          id: "00000000-0000-7000-8000-000000000102",
          customerId: "00000000-0000-7000-8000-000000000201",
          customer: { id: "00000000-0000-7000-8000-000000000201", name: "Ana Pérez" },
          invoice: null,
          description: "Jogger gris",
          productCode: "J-02",
          variantLabel: "M",
          quantity: 1,
          lineTotal: "15000.00",
          paidAmount: "15000.00",
          isDelivered: true,
          purchasedAt: "2026-12-14",
          deliveredAt: new Date("2026-12-16T10:00:00.000Z"),
        }),
      ],
      recentInvoices: [
        mapDashboardInvoice({
          id: "00000000-0000-7000-8000-000000000301",
          invoiceNumber: 42,
          customerId: "00000000-0000-7000-8000-000000000201",
          customer: { id: "00000000-0000-7000-8000-000000000201", name: "Ana Pérez" },
          period: { id: "00000000-0000-7000-8000-000000000401", name: "Corte 15 Dic" },
          issueDate: "2026-12-15",
          dueDate: "2026-12-30",
          status: "pending",
          total: "13500.00",
          items: [
            { id: "1", quantity: 2 },
            { id: "2", quantity: 1 },
          ],
          payments: [{ amount: "4000.00" }],
        }),
      ],
      recentPayments: [
        mapDashboardPayment(
          {
            id: "00000000-0000-7000-8000-000000000501",
            customerId: null,
            customer: null,
            invoiceId: "00000000-0000-7000-8000-000000000301",
            invoice: {
              id: "00000000-0000-7000-8000-000000000301",
              invoiceNumber: 42,
              customerId: "00000000-0000-7000-8000-000000000201",
            },
            invoiceItemId: null,
            invoiceItem: null,
            amount: "4000.00",
            method: "sinpe",
            reference: "998877",
            notes: "Abono inicial",
            paidAt: new Date("2026-12-15T12:00:00.000Z"),
          },
          new Map([["00000000-0000-7000-8000-000000000201", "Ana Pérez"]]),
        ),
      ],
    };

    const repo: DashboardRepo = {
      async getDashboard(limit) {
        requestedLimit = limit;
        return expected;
      },
    };

    const app = createDashboardRoutes(repo, allowAuth);
    const res = await app.request("/");
    expect(res.status).toBe(200);
    expect(requestedLimit).toBe(5);

    const body = (await res.json()) as DashboardResponse;
    expect(body.recentPurchases).toHaveLength(1);
    expect(body.recentPurchases[0]?.paymentStatus).toBe("partial");
    expect(body.recentPurchases[0]?.remainingAmount).toBe("8000.00");

    expect(body.completedOrders).toHaveLength(1);
    expect(body.completedOrders[0]?.paymentStatus).toBe("paid");
    expect(body.completedOrders[0]?.isDelivered).toBe(true);

    expect(body.recentInvoices).toHaveLength(1);
    expect(body.recentInvoices[0]?.status).toBe("partial");
    expect(body.recentInvoices[0]?.itemsCount).toBe(3);
    expect(body.recentInvoices[0]?.paidAmount).toBe("4000.00");
    expect(body.recentInvoices[0]?.remainingAmount).toBe("9500.00");

    expect(body.recentPayments).toHaveLength(1);
    expect(body.recentPayments[0]?.customerName).toBe("Ana Pérez");
    expect(body.recentPayments[0]?.customerId).toBe("00000000-0000-7000-8000-000000000201");
    expect(body.recentPayments[0]?.invoiceNumber).toBe(42);
  });

  test("maps uninvoiced payment directly from customer relation", () => {
    const item = mapDashboardPayment(
      {
        id: "p-2",
        customerId: "c-2",
        customer: { id: "c-2", name: "Luis Mora" },
        invoiceId: null,
        invoice: null,
        invoiceItemId: "i-2",
        invoiceItem: { id: "i-2", description: "Camisa azul" },
        amount: "2500.00",
        method: "cash",
        reference: null,
        notes: null,
        paidAt: new Date("2026-12-16T08:00:00.000Z"),
      },
      new Map(),
    );
    expect(item.customerId).toBe("c-2");
    expect(item.customerName).toBe("Luis Mora");
    expect(item.invoiceId).toBeNull();
    expect(item.itemDescription).toBe("Camisa azul");
  });
});
