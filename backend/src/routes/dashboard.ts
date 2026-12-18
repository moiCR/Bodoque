import { Hono, type MiddlewareHandler } from "hono";
import { requireAuth, type AuthVariables } from "../middleware/session";
import {
  computeInvoicePaymentState,
  enrichPurchasePayment,
  type InvoiceStatusValue,
  type PaymentMethodValue,
} from "./customer-billing";

export interface DashboardPurchaseItem {
  id: string;
  customerId: string;
  customerName: string;
  description: string;
  productCode: string | null;
  variantLabel: string | null;
  quantity: number;
  lineTotal: string;
  paidAmount: string;
  remainingAmount: string;
  paymentStatus: "pending" | "partial" | "paid";
  isDelivered: boolean;
  purchasedAt: string;
  deliveredAt: Date | string | null;
  invoiceNumber: number | null;
}

export interface DashboardInvoiceItem {
  id: string;
  invoiceNumber: number;
  customerId: string;
  customerName: string;
  periodName: string | null;
  issueDate: string;
  dueDate: string;
  status: InvoiceStatusValue;
  total: string;
  paidAmount: string;
  remainingAmount: string;
  itemsCount: number;
}

export interface DashboardPaymentItem {
  id: string;
  customerId: string | null;
  customerName: string;
  invoiceId: string | null;
  invoiceNumber: number | null;
  invoiceItemId: string | null;
  itemDescription: string | null;
  amount: string;
  method: PaymentMethodValue;
  reference: string | null;
  notes: string | null;
  paidAt: Date | string;
}

export interface DashboardResponse {
  recentPurchases: DashboardPurchaseItem[];
  completedOrders: DashboardPurchaseItem[];
  recentInvoices: DashboardInvoiceItem[];
  recentPayments: DashboardPaymentItem[];
}

export interface DashboardRepo {
  getDashboard(limit: number): Promise<DashboardResponse>;
}

export interface RawDashboardPurchaseRow {
  id: string;
  customerId: string;
  customer: { id: string; name: string };
  invoice: { id: string; invoiceNumber: number } | null;
  description: string;
  productCode: string | null;
  variantLabel: string | null;
  quantity: number;
  lineTotal: string;
  paidAmount: string;
  isDelivered: boolean;
  purchasedAt: string;
  deliveredAt: Date | null;
}

export interface RawDashboardInvoiceRow {
  id: string;
  invoiceNumber: number;
  customerId: string;
  customer: { id: string; name: string };
  period: { id: string; name: string } | null;
  issueDate: string;
  dueDate: string;
  status: InvoiceStatusValue;
  total: string;
  items: Array<{ id: string; quantity: number }>;
  payments: Array<{ amount: string }>;
}

export interface RawDashboardPaymentRow {
  id: string;
  customerId: string | null;
  customer: { id: string; name: string } | null;
  invoiceId: string | null;
  invoice: { id: string; invoiceNumber: number; customerId: string } | null;
  invoiceItemId: string | null;
  invoiceItem: { id: string; description: string } | null;
  amount: string;
  method: PaymentMethodValue;
  reference: string | null;
  notes: string | null;
  paidAt: Date;
}

export function mapDashboardPurchase(row: RawDashboardPurchaseRow): DashboardPurchaseItem {
  const payment = enrichPurchasePayment(row.lineTotal, row.paidAmount);
  return {
    id: row.id,
    customerId: row.customerId,
    customerName: row.customer.name,
    description: row.description,
    productCode: row.productCode,
    variantLabel: row.variantLabel,
    quantity: row.quantity,
    lineTotal: row.lineTotal,
    paidAmount: payment.paidAmount,
    remainingAmount: payment.remainingAmount,
    paymentStatus: payment.paymentStatus,
    isDelivered: row.isDelivered,
    purchasedAt: row.purchasedAt,
    deliveredAt: row.deliveredAt,
    invoiceNumber: row.invoice?.invoiceNumber ?? null,
  };
}

export function mapDashboardInvoice(row: RawDashboardInvoiceRow): DashboardInvoiceItem {
  const paymentState = computeInvoicePaymentState(row.total, row.payments);
  const effectiveStatus: InvoiceStatusValue =
    row.status === "cancelled" || row.status === "draft" || row.status === "overdue"
      ? row.status
      : paymentState.status;

  let itemsCount = 0;
  for (const item of row.items) {
    itemsCount += item.quantity;
  }

  return {
    id: row.id,
    invoiceNumber: row.invoiceNumber,
    customerId: row.customerId,
    customerName: row.customer.name,
    periodName: row.period?.name ?? null,
    issueDate: row.issueDate,
    dueDate: row.dueDate,
    status: effectiveStatus,
    total: row.total,
    paidAmount: paymentState.paidAmount,
    remainingAmount: paymentState.remainingAmount,
    itemsCount,
  };
}

export function mapDashboardPayment(
  row: RawDashboardPaymentRow,
  fallbackCustomerNames: ReadonlyMap<string, string>,
): DashboardPaymentItem {
  const resolvedCustomerId = row.customer?.id ?? row.customerId ?? row.invoice?.customerId ?? null;
  const resolvedCustomerName =
    row.customer?.name ??
    (resolvedCustomerId ? fallbackCustomerNames.get(resolvedCustomerId) : undefined) ??
    "Cliente";

  return {
    id: row.id,
    customerId: resolvedCustomerId,
    customerName: resolvedCustomerName,
    invoiceId: row.invoiceId,
    invoiceNumber: row.invoice?.invoiceNumber ?? null,
    invoiceItemId: row.invoiceItemId,
    itemDescription: row.invoiceItem?.description ?? null,
    amount: row.amount,
    method: row.method,
    reference: row.reference,
    notes: row.notes,
    paidAt: row.paidAt,
  };
}

export const defaultDashboardRepo: DashboardRepo = {
  async getDashboard(limit = 5) {
    const { db } = await import("../prisma/db");

    const [purchasesRows, completedRows, invoicesRows, paymentsRows] = await Promise.all([
      db.orm.public.InvoiceItem.include("customer", (c) => c.select("id", "name"))
        .include("invoice", (i) => i.select("id", "invoiceNumber"))
        .orderBy([(i) => i.createdAt.desc(), (i) => i.purchasedAt.desc()])
        .limit(limit)
        .all(),
      db.orm.public.InvoiceItem.where({ isDelivered: true })
        .include("customer", (c) => c.select("id", "name"))
        .include("invoice", (i) => i.select("id", "invoiceNumber"))
        .orderBy([(i) => i.deliveredAt.desc(), (i) => i.updatedAt.desc()])
        .limit(limit)
        .all(),
      db.orm.public.Invoice.where((inv) => inv.status.neq("cancelled"))
        .include("customer", (c) => c.select("id", "name"))
        .include("period", (p) => p.select("id", "name"))
        .include("items", (i) => i.select("id", "quantity"))
        .include("payments", (p) => p.select("amount"))
        .orderBy([(inv) => inv.createdAt.desc(), (inv) => inv.invoiceNumber.desc()])
        .limit(limit)
        .all(),
      db.orm.public.Payment.include("customer", (c) => c.select("id", "name"))
        .include("invoice", (i) => i.select("id", "invoiceNumber", "customerId"))
        .include("invoiceItem", (it) => it.select("id", "description"))
        .orderBy([(p) => p.paidAt.desc(), (p) => p.createdAt.desc()])
        .limit(limit)
        .all(),
    ]);

    const missingCustomerIds = Array.from(
      new Set(
        paymentsRows
          .filter((p) => !p.customer && p.invoice?.customerId)
          .map((p) => p.invoice!.customerId),
      ),
    );

    const fallbackCustomerNames = new Map<string, string>();
    if (missingCustomerIds.length > 0) {
      const customers = await db.orm.public.Customer.where((c) => c.id.in(missingCustomerIds))
        .select("id", "name")
        .all();
      for (const customer of customers) {
        fallbackCustomerNames.set(customer.id, customer.name);
      }
    }

    return {
      recentPurchases: purchasesRows.map((row) =>
        mapDashboardPurchase(row as unknown as RawDashboardPurchaseRow),
      ),
      completedOrders: completedRows.map((row) =>
        mapDashboardPurchase(row as unknown as RawDashboardPurchaseRow),
      ),
      recentInvoices: invoicesRows.map((row) =>
        mapDashboardInvoice(row as unknown as RawDashboardInvoiceRow),
      ),
      recentPayments: paymentsRows.map((row) =>
        mapDashboardPayment(row as unknown as RawDashboardPaymentRow, fallbackCustomerNames),
      ),
    };
  },
};

export function createDashboardRoutes(
  repo: DashboardRepo = defaultDashboardRepo,
  authMiddleware: MiddlewareHandler<{ Variables: AuthVariables }> = requireAuth,
) {
  const routes = new Hono<{ Variables: AuthVariables }>();
  routes.use("*", authMiddleware);

  routes.get("/", async (c) => {
    const data = await repo.getDashboard(5);
    return c.json(data, 200);
  });

  return routes;
}

export const dashboardRoutes = createDashboardRoutes();
