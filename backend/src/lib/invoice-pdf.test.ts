import { describe, expect, test } from "bun:test";
import { PDFDocument } from "pdf-lib";
import {
  buildItemLineText,
  formatInvoiceAmount,
  formatSpanishDateUpper,
  generateBatchInvoicesPdf,
  generateInvoicePdf,
  type InvoicePdfData,
} from "./invoice-pdf";

function pdfHeader(bytes: Uint8Array): string {
  return new TextDecoder().decode(bytes.slice(0, 5));
}

describe("invoice-pdf helpers", () => {
  test("formats ISO dates to uppercase Spanish format", () => {
    expect(formatSpanishDateUpper("2026-12-10")).toBe("10 DICIEMBRE 2026");
    expect(formatSpanishDateUpper("2027-01-01")).toBe("1 ENERO 2027");
    expect(formatSpanishDateUpper("2026-09-15T12:00:00Z")).toBe("15 SEPTIEMBRE 2026");
  });

  test("formats colones without decimals for whole amounts and keeps decimals if fractional", () => {
    expect(formatInvoiceAmount("17950.00")).toBe("17,950");
    expect(formatInvoiceAmount(2000)).toBe("2,000");
    expect(formatInvoiceAmount("19950.50")).toBe("19,950.50");
    expect(formatInvoiceAmount("0.00")).toBe("0");
  });

  test("builds uppercase product line avoiding duplicate variant or code", () => {
    expect(
      buildItemLineText({
        quantity: 1,
        description: "Pantalón celeste",
        variantLabel: "Talla 6",
        productCode: "CJS0050",
        unitPrice: "17950.00",
        lineTotal: "17950.00",
      }),
    ).toBe("1 PANTALÓN CELESTE TALLA 6-COD: CJS0050");

    expect(
      buildItemLineText({
        quantity: 2,
        description: "BLUSA PARA DAMA ROJO TALLA M",
        variantLabel: "Talla M",
        productCode: "2922",
        unitPrice: "7000.00",
        lineTotal: "14000.00",
      }),
    ).toBe("2 BLUSA PARA DAMA ROJO TALLA M-COD: 2922");
  });
});

describe("invoice-pdf generation", () => {
  const sampleInvoice: InvoicePdfData = {
    invoiceNumber: 399,
    customerName: "Lucia Ivette Fariña Ñuñez",
    issueDate: "2026-12-10",
    dueDate: "2027-01-01",
    items: [
      {
        quantity: 1,
        description: "Pantalón celeste",
        variantLabel: "Talla 6",
        productCode: "CJS0050",
        unitPrice: "17950.00",
        lineTotal: "17950.00",
      },
      {
        quantity: 2,
        description: "Blusa manga larga con diseño navideño y descripción muy larga para probar ajuste de línea automático",
        variantLabel: "Talla M",
        productCode: "XNV2235000",
        note: "Prioridad",
        unitPrice: "7000.00",
        lineTotal: "14000.00",
      },
    ],
    subtotal: "31950.00",
    shippingCost: "2000.00",
    discount: "0.00",
    total: "33950.00",
    paidAmount: "0.00",
    remainingAmount: "33950.00",
  };

  test("generates a valid single-page Letter PDF for typical invoice", async () => {
    const bytes = await generateInvoicePdf(sampleInvoice);
    expect(pdfHeader(bytes)).toBe("%PDF-");
    expect(bytes.byteLength).toBeGreaterThan(2000);

    const parsed = await PDFDocument.load(bytes);
    expect(parsed.getPageCount()).toBe(1);
    const { width, height } = parsed.getPage(0).getSize();
    expect(width).toBe(612);
    expect(height).toBe(792);
  });

  test("generates PDF with ABONADO and SALDO when paidAmount > 0", async () => {
    const bytes = await generateInvoicePdf({
      ...sampleInvoice,
      paidAmount: "10000.00",
      remainingAmount: "23950.00",
      discount: "500.00",
    });
    expect(pdfHeader(bytes)).toBe("%PDF-");
    const parsed = await PDFDocument.load(bytes);
    expect(parsed.getPageCount()).toBe(1);
  });

  test("paginates cleanly onto multiple Letter pages when invoice has many items", async () => {
    const manyItems = Array.from({ length: 58 }, (_, i) => ({
      quantity: 1,
      description: `Producto de prueba extendido #${i + 1} con detalle adicional`,
      productCode: `COD${String(i + 1).padStart(4, "0")}`,
      unitPrice: "4500.00",
      lineTotal: "4500.00",
    }));

    const bytes = await generateInvoicePdf({
      ...sampleInvoice,
      items: manyItems,
      subtotal: "261000.00",
      total: "263000.00",
    });

    const parsed = await PDFDocument.load(bytes);
    expect(parsed.getPageCount()).toBeGreaterThan(1);
  });

  test("generates 2x2 batch PDF with 4 invoices per page", async () => {
    const batch = Array.from({ length: 5 }, (_, i) => ({
      ...sampleInvoice,
      invoiceNumber: 400 + i,
    }));
    const bytes = await generateBatchInvoicesPdf(batch);
    expect(pdfHeader(bytes)).toBe("%PDF-");

    const parsed = await PDFDocument.load(bytes);
    expect(parsed.getPageCount()).toBe(2);
  });

  test("allocates 1x2 full-height vertical column when an invoice overflows quarter page in batch", async () => {
    const longInvoice: InvoicePdfData = {
      ...sampleInvoice,
      invoiceNumber: 500,
      items: Array.from({ length: 30 }, (_, i) => ({
        quantity: 1,
        description: `Producto largo #${i + 1}`,
        productCode: `C${String(i + 1).padStart(4, "0")}`,
        unitPrice: "3500.00",
        lineTotal: "3500.00",
      })),
      subtotal: "105000.00",
      total: "107000.00",
    };

    const bytes = await generateBatchInvoicesPdf([
      sampleInvoice,
      longInvoice,
      { ...sampleInvoice, invoiceNumber: 501 },
      { ...sampleInvoice, invoiceNumber: 502 },
    ]);
    expect(pdfHeader(bytes)).toBe("%PDF-");

    const parsed = await PDFDocument.load(bytes);
    expect(parsed.getPageCount()).toBe(2);
  });
});
