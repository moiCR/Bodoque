export interface InvoiceItem {
  quantity: number;
  description: string;
  productCode?: string | null;
  variantLabel?: string | null;
  note?: string | null;
  purchasedAt?: string | null;
  unitPrice: string | number;
  lineTotal: string | number;
}

export interface InvoiceData {
  invoiceNumber: number;
  customerName: string;
  customerAddress?: string | null;
  customerPhone?: string | null;
  periodStart?: string | null;
  issueDate: string;
  dueDate: string;
  status?: string;
  items: InvoiceItem[];
  subtotal: string | number;
  shippingCost: string | number;
  discount: string | number;
  total: string | number;
  paidAmount?: string | number;
  remainingAmount?: string | number;
  notes?: string | null;
}

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function formatColones(value: string | number | undefined): string {
  const num = Number(value ?? 0);
  if (!Number.isFinite(num)) return "₡0.00";
  return `₡${num.toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

function statusLabel(status?: string): string {
  switch (status) {
    case "paid":
      return "Pagada";
    case "partial":
      return "Abonada";
    case "overdue":
      return "Vencida";
    case "cancelled":
      return "Cancelada";
    case "draft":
      return "Borrador";
    default:
      return "Pendiente";
  }
}

export function renderInvoiceHtml(data: InvoiceData): string {
  const rows = data.items
    .map((item) => {
      const meta = [item.productCode, item.variantLabel, item.purchasedAt, item.note]
        .filter((v): v is string => Boolean(v && v.trim()))
        .map(escapeHtml)
        .join(" · ");

      return `
        <tr>
          <td class="num">${item.quantity}</td>
          <td>
            <div class="desc">${escapeHtml(item.description)}</div>
            ${meta ? `<div class="meta">${meta}</div>` : ""}
          </td>
          <td class="num">${formatColones(item.unitPrice)}</td>
          <td class="num strong">${formatColones(item.lineTotal)}</td>
        </tr>
      `;
    })
    .join("");

  const periodRange = data.periodStart
    ? `${escapeHtml(data.periodStart)} → ${escapeHtml(data.issueDate)}`
    : escapeHtml(data.issueDate);

  const paidNum = Number(data.paidAmount ?? 0);
  const remainingNum = Number(data.remainingAmount ?? data.total);

  return `<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="UTF-8" />
  <title>Factura #${data.invoiceNumber} — Bodoque</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      color: #152840;
      background: #ffffff;
      font-size: 13px;
      line-height: 1.5;
      padding: 24px;
    }
    .header {
      display: flex;
      justify-content: space-between;
      align-items: flex-start;
      border-bottom: 2px solid #e7effa;
      padding-bottom: 18px;
      margin-bottom: 20px;
    }
    .brand { font-size: 24px; font-weight: 700; color: #19365f; letter-spacing: -0.02em; }
    .sub { color: #516780; font-size: 12px; margin-top: 2px; }
    .inv-meta { text-align: right; }
    .inv-num { font-size: 20px; font-weight: 700; color: #19365f; }
    .badge {
      display: inline-block;
      margin-top: 6px;
      padding: 3px 10px;
      border-radius: 999px;
      font-size: 11px;
      font-weight: 600;
      background: #e7effa;
      color: #19365f;
    }
    .grid {
      display: flex;
      justify-content: space-between;
      gap: 24px;
      margin-bottom: 22px;
      padding: 14px 16px;
      border: 1px solid #d3dfee;
      border-radius: 12px;
      background: #f8fbff;
    }
    .label { font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; color: #516780; font-weight: 600; }
    .value { font-size: 13px; font-weight: 600; color: #152840; margin-top: 2px; }
    table { width: 100%; border-collapse: collapse; margin-bottom: 20px; }
    th {
      text-align: left;
      font-size: 11px;
      text-transform: uppercase;
      letter-spacing: 0.04em;
      color: #516780;
      padding: 10px 8px;
      border-bottom: 1px solid #d3dfee;
    }
    th.num, td.num { text-align: right; white-space: nowrap; }
    td { padding: 10px 8px; border-bottom: 1px solid #eef3fa; vertical-align: top; }
    .desc { font-weight: 600; color: #152840; }
    .meta { font-size: 11px; color: #516780; margin-top: 2px; }
    .strong { font-weight: 600; }
    .summary {
      margin-left: auto;
      width: 280px;
      border: 1px solid #d3dfee;
      border-radius: 12px;
      padding: 14px 16px;
      background: #f8fbff;
    }
    .summary-row { display: flex; justify-content: space-between; margin-bottom: 6px; font-size: 13px; }
    .summary-total {
      display: flex;
      justify-content: space-between;
      padding-top: 8px;
      margin-top: 8px;
      border-top: 1px solid #d3dfee;
      font-size: 16px;
      font-weight: 700;
      color: #19365f;
    }
    .notes {
      margin-top: 20px;
      padding: 12px 14px;
      border-radius: 10px;
      border: 1px solid #d3dfee;
      color: #516780;
      font-size: 12px;
    }
  </style>
</head>
<body>
  <div class="header">
    <div>
      <div class="brand">Bodoque</div>
      <div class="sub">Comprobante de factura</div>
    </div>
    <div class="inv-meta">
      <div class="inv-num">Factura #${data.invoiceNumber}</div>
      <div class="badge">${escapeHtml(statusLabel(data.status))}</div>
    </div>
  </div>

  <div class="grid">
    <div>
      <div class="label">Cliente</div>
      <div class="value">${escapeHtml(data.customerName)}</div>
      ${data.customerPhone ? `<div class="sub">${escapeHtml(data.customerPhone)}</div>` : ""}
      ${data.customerAddress ? `<div class="sub">${escapeHtml(data.customerAddress)}</div>` : ""}
    </div>
    <div>
      <div class="label">Período facturado</div>
      <div class="value">${periodRange}</div>
      <div class="sub">Emisión: ${escapeHtml(data.issueDate)} · Vence: ${escapeHtml(data.dueDate)}</div>
    </div>
  </div>

  <table>
    <thead>
      <tr>
        <th class="num">Cant.</th>
        <th>Producto / Detalle</th>
        <th class="num">P. Unitario</th>
        <th class="num">Total</th>
      </tr>
    </thead>
    <tbody>
      ${rows}
    </tbody>
  </table>

  <div class="summary">
    <div class="summary-row"><span>Subtotal</span><span>${formatColones(data.subtotal)}</span></div>
    <div class="summary-row"><span>Envío</span><span>${formatColones(data.shippingCost)}</span></div>
    ${Number(data.discount) > 0 ? `<div class="summary-row"><span>Descuento</span><span>-${formatColones(data.discount)}</span></div>` : ""}
    <div class="summary-total"><span>Total</span><span>${formatColones(data.total)}</span></div>
    ${paidNum > 0 ? `<div class="summary-row" style="margin-top:8px;color:#166b50;"><span>Abonado</span><span>${formatColones(paidNum)}</span></div>` : ""}
    <div class="summary-row" style="font-weight:600;"><span>Saldo pendiente</span><span>${formatColones(remainingNum)}</span></div>
  </div>

  ${data.notes ? `<div class="notes"><strong>Notas:</strong> ${escapeHtml(data.notes)}</div>` : ""}
</body>
</html>`;
}
