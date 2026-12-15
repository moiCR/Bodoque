import fontkit from "@pdf-lib/fontkit";
import { PDFDocument, rgb, type PDFFont, type PDFPage } from "pdf-lib";

export interface InvoicePdfItem {
  quantity: number;
  description: string;
  productCode?: string | null;
  variantLabel?: string | null;
  note?: string | null;
  unitPrice: string | number;
  lineTotal: string | number;
}

export interface InvoicePdfData {
  invoiceNumber: number;
  customerName: string;
  issueDate: string;
  dueDate: string;
  items: InvoicePdfItem[];
  subtotal: string | number;
  shippingCost: string | number;
  discount: string | number;
  total: string | number;
  paidAmount?: string | number;
  remainingAmount?: string | number;
  notes?: string | null;
}

interface EmbeddedFonts {
  regular: PDFFont;
  bold: PDFFont;
}

interface BoxStyle {
  paddingX: number;
  paddingTop: number;
  paddingBottom: number;
  titleSize: number;
  metaSize: number;
  itemSize: number;
  lineHeight: number;
  itemGap: number;
  totalSize: number;
  totalLineHeight: number;
  priceGutter: number;
  minPriceColWidth: number;
}

interface BoxRect {
  x: number;
  topY: number;
  width: number;
  height: number;
}

interface TotalRow {
  label: string;
  value: string;
  bold: boolean;
}

interface PreparedItem {
  lines: string[];
  amount: string;
}

const LETTER_WIDTH = 612;
const LETTER_HEIGHT = 792;
const BLACK = rgb(0, 0, 0);

const SPANISH_MONTHS = [
  "ENERO",
  "FEBRERO",
  "MARZO",
  "ABRIL",
  "MAYO",
  "JUNIO",
  "JULIO",
  "AGOSTO",
  "SEPTIEMBRE",
  "OCTUBRE",
  "NOVIEMBRE",
  "DICIEMBRE",
] as const;

const INDIVIDUAL_STYLE: BoxStyle = {
  paddingX: 16,
  paddingTop: 14,
  paddingBottom: 14,
  titleSize: 11,
  metaSize: 10,
  itemSize: 9.5,
  lineHeight: 13,
  itemGap: 2,
  totalSize: 10,
  totalLineHeight: 14.5,
  priceGutter: 14,
  minPriceColWidth: 60,
};

const BATCH_STYLE: BoxStyle = {
  paddingX: 9,
  paddingTop: 9,
  paddingBottom: 9,
  titleSize: 8.5,
  metaSize: 7.5,
  itemSize: 7.2,
  lineHeight: 9.6,
  itemGap: 1.2,
  totalSize: 7.5,
  totalLineHeight: 10.5,
  priceGutter: 8,
  minPriceColWidth: 42,
};

let cachedFontBytes: Promise<{ regular: Uint8Array; bold: Uint8Array }> | null = null;

async function loadFontBytes(): Promise<{ regular: Uint8Array; bold: Uint8Array }> {
  if (!cachedFontBytes) {
    cachedFontBytes = Promise.all([
      Bun.file(new URL("../assets/fonts/Geist-Regular.ttf", import.meta.url)).bytes(),
      Bun.file(new URL("../assets/fonts/Geist-Bold.ttf", import.meta.url)).bytes(),
    ]).then(([regular, bold]) => ({ regular, bold }));
  }
  return cachedFontBytes;
}

async function createConfiguredDoc(): Promise<{ doc: PDFDocument; fonts: EmbeddedFonts }> {
  const doc = await PDFDocument.create();
  doc.registerFontkit(fontkit);
  const { regular: regBytes, bold: boldBytes } = await loadFontBytes();
  const [regular, bold] = await Promise.all([
    doc.embedFont(regBytes),
    doc.embedFont(boldBytes),
  ]);
  return { doc, fonts: { regular, bold } };
}

function parseCents(value: string | number | undefined): number {
  if (value == null) return 0;
  const num = typeof value === "number" ? value : Number(String(value).replace(/,/g, "").trim());
  if (!Number.isFinite(num)) return 0;
  return Math.round(num * 100);
}

export function formatSpanishDateUpper(isoDate: string): string {
  const datePart = isoDate.trim().slice(0, 10);
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(datePart);
  if (!match) {
    return isoDate.trim().toUpperCase();
  }
  const year = Number(match[1]);
  const monthIdx = Number(match[2]) - 1;
  const day = Number(match[3]);
  const monthName = SPANISH_MONTHS[monthIdx];
  if (!monthName || day < 1 || day > 31) {
    return isoDate.trim().toUpperCase();
  }
  return `${day} ${monthName} ${year}`;
}

export function formatInvoiceAmount(value: string | number | undefined): string {
  const cents = parseCents(value);
  const sign = cents < 0 ? "-" : "";
  const absCents = Math.abs(cents);
  const whole = Math.floor(absCents / 100);
  const rem = absCents % 100;
  const wholeStr = whole.toLocaleString("en-US");
  if (rem === 0) {
    return `${sign}${wholeStr}`;
  }
  return `${sign}${wholeStr}.${String(rem).padStart(2, "0")}`;
}

export function buildItemLineText(item: InvoicePdfItem): string {
  const qty = Math.max(1, Math.trunc(item.quantity));
  let text = item.description.trim().replace(/\s+/g, " ").toUpperCase();

  const variant = item.variantLabel?.trim().replace(/\s+/g, " ").toUpperCase();
  if (variant && !text.includes(variant)) {
    text = `${text} ${variant}`;
  }

  const code = item.productCode?.trim().replace(/\s+/g, " ").toUpperCase();
  if (code && !text.includes(code)) {
    text = `${text}-COD: ${code}`;
  }

  const note = item.note?.trim().replace(/\s+/g, " ").toUpperCase();
  if (note) {
    text = `${text} (${note})`;
  }

  return `${qty} ${text}`;
}

export function wrapTextLines(
  text: string,
  font: PDFFont,
  fontSize: number,
  maxWidth: number,
): string[] {
  const clean = text.trim().replace(/\s+/g, " ");
  if (!clean) return [""];
  if (maxWidth <= 20) return [clean];

  const words = clean.split(" ");
  const lines: string[] = [];
  let current = "";

  const pushOversizedWord = (word: string) => {
    let chunk = "";
    for (const ch of word) {
      const next = chunk + ch;
      if (font.widthOfTextAtSize(next, fontSize) <= maxWidth || chunk.length === 0) {
        chunk = next;
      } else {
        lines.push(chunk);
        chunk = ch;
      }
    }
    if (chunk) {
      current = chunk;
    }
  };

  for (const word of words) {
    const candidate = current ? `${current} ${word}` : word;
    if (font.widthOfTextAtSize(candidate, fontSize) <= maxWidth) {
      current = candidate;
      continue;
    }
    if (current) {
      lines.push(current);
      current = "";
    }
    if (font.widthOfTextAtSize(word, fontSize) <= maxWidth) {
      current = word;
    } else {
      pushOversizedWord(word);
    }
  }

  if (current) {
    lines.push(current);
  }
  return lines.length > 0 ? lines : [""];
}

function buildTotalRows(data: InvoicePdfData): TotalRow[] {
  const rows: TotalRow[] = [
    {
      label: "ENVIO",
      value: formatInvoiceAmount(data.shippingCost),
      bold: false,
    },
  ];

  if (parseCents(data.discount) > 0) {
    rows.push({
      label: "DESCUENTO",
      value: `-${formatInvoiceAmount(data.discount)}`,
      bold: false,
    });
  }

  rows.push({
    label: "TOTAL",
    value: formatInvoiceAmount(data.total),
    bold: true,
  });

  if (parseCents(data.paidAmount) > 0) {
    rows.push({
      label: "ABONADO",
      value: formatInvoiceAmount(data.paidAmount),
      bold: false,
    });
    rows.push({
      label: "SALDO",
      value: formatInvoiceAmount(data.remainingAmount ?? 0),
      bold: true,
    });
  }

  return rows;
}

function drawRightAlignedText(
  page: PDFPage,
  text: string,
  rightX: number,
  y: number,
  font: PDFFont,
  size: number,
) {
  const width = font.widthOfTextAtSize(text, size);
  page.drawText(text, {
    x: rightX - width,
    y,
    size,
    font,
    color: BLACK,
  });
}

function prepareItemsAndLayout(
  data: InvoicePdfData,
  fonts: EmbeddedFonts,
  boxWidth: number,
  style: BoxStyle,
): { prepared: PreparedItem[]; totalRows: TotalRow[]; descMaxWidth: number } {
  const totalRows = buildTotalRows(data);

  let maxPriceWidth = style.minPriceColWidth;
  for (const item of data.items) {
    const amount = formatInvoiceAmount(item.lineTotal);
    maxPriceWidth = Math.max(maxPriceWidth, fonts.regular.widthOfTextAtSize(amount, style.itemSize));
  }
  for (const row of totalRows) {
    const f = row.bold ? fonts.bold : fonts.regular;
    maxPriceWidth = Math.max(maxPriceWidth, f.widthOfTextAtSize(row.value, style.totalSize));
  }

  const innerWidth = boxWidth - style.paddingX * 2;
  const descMaxWidth = Math.max(80, innerWidth - maxPriceWidth - style.priceGutter);

  const prepared: PreparedItem[] = data.items.map((item) => ({
    lines: wrapTextLines(buildItemLineText(item), fonts.regular, style.itemSize, descMaxWidth),
    amount: formatInvoiceAmount(item.lineTotal),
  }));

  return { prepared, totalRows, descMaxWidth };
}

function itemHeight(item: PreparedItem, style: BoxStyle): number {
  return item.lines.length * style.lineHeight + style.itemGap;
}

function headerBlockHeight(
  data: InvoicePdfData,
  fonts: EmbeddedFonts,
  boxWidth: number,
  style: BoxStyle,
  continuation: boolean,
): { height: number; nameLines: string[] } {
  const innerWidth = boxWidth - style.paddingX * 2;
  const nameText = `NOMBRE: ${data.customerName.trim().toUpperCase()}`;
  const nameLines = wrapTextLines(nameText, fonts.bold, style.metaSize, innerWidth);
  const titleGap = style.lineHeight + 3;
  const metaLinesCount = continuation ? nameLines.length : nameLines.length + 2;
  const metaGap = metaLinesCount * style.lineHeight + 5;
  return {
    height: style.paddingTop + titleGap + metaGap,
    nameLines,
  };
}

function totalsBlockHeight(totalRows: TotalRow[], style: BoxStyle): number {
  return 10 + totalRows.length * style.totalLineHeight + style.paddingBottom;
}

function drawInvoiceSection(
  page: PDFPage,
  fonts: EmbeddedFonts,
  data: InvoicePdfData,
  itemsSlice: PreparedItem[],
  totalRows: TotalRow[] | null,
  nameLines: string[],
  rect: BoxRect,
  style: BoxStyle,
  continuation: boolean,
) {
  const bottomY = rect.topY - rect.height;
  page.drawRectangle({
    x: rect.x,
    y: bottomY,
    width: rect.width,
    height: rect.height,
    borderColor: BLACK,
    borderWidth: 1,
  });

  const leftX = rect.x + style.paddingX;
  const rightX = rect.x + rect.width - style.paddingX;
  let cursorY = rect.topY - style.paddingTop - style.titleSize;

  const title = continuation ? "FACTURA E-COMMERCE (CONT.)" : "FACTURA E-COMMERCE";
  const titleWidth = fonts.bold.widthOfTextAtSize(title, style.titleSize);
  const invoiceNumStr = String(data.invoiceNumber);
  const numWidth = fonts.regular.widthOfTextAtSize(invoiceNumStr, style.metaSize);
  const centeredTitleX = rect.x + (rect.width - titleWidth) / 2;
  const maxTitleX = rightX - numWidth - 8 - titleWidth;

  page.drawText(title, {
    x: Math.max(leftX, Math.min(centeredTitleX, maxTitleX)),
    y: cursorY,
    size: style.titleSize,
    font: fonts.bold,
    color: BLACK,
  });
  drawRightAlignedText(page, invoiceNumStr, rightX, cursorY, fonts.regular, style.metaSize);

  cursorY -= style.lineHeight + 3;

  for (const line of nameLines) {
    page.drawText(line, {
      x: leftX,
      y: cursorY,
      size: style.metaSize,
      font: fonts.bold,
      color: BLACK,
    });
    cursorY -= style.lineHeight;
  }

  if (!continuation) {
    page.drawText(`FECHA: ${formatSpanishDateUpper(data.issueDate)}`, {
      x: leftX,
      y: cursorY,
      size: style.metaSize,
      font: fonts.regular,
      color: BLACK,
    });
    cursorY -= style.lineHeight;

    page.drawText(`FECHA VENCIMIENTO: ${formatSpanishDateUpper(data.dueDate)}`, {
      x: leftX,
      y: cursorY,
      size: style.metaSize,
      font: fonts.regular,
      color: BLACK,
    });
    cursorY -= style.lineHeight;
  }

  cursorY -= 5;

  for (const item of itemsSlice) {
    for (let li = 0; li < item.lines.length; li += 1) {
      const lineText = item.lines[li]!;
      page.drawText(lineText, {
        x: leftX,
        y: cursorY,
        size: style.itemSize,
        font: fonts.regular,
        color: BLACK,
      });
      if (li === 0) {
        drawRightAlignedText(
          page,
          item.amount,
          rightX,
          cursorY,
          fonts.regular,
          style.itemSize,
        );
      }
      cursorY -= style.lineHeight;
    }
    cursorY -= style.itemGap;
  }

  if (totalRows && totalRows.length > 0) {
    let labelWidth = 0;
    let valueWidth = style.minPriceColWidth;
    for (const row of totalRows) {
      const f = row.bold ? fonts.bold : fonts.regular;
      labelWidth = Math.max(labelWidth, f.widthOfTextAtSize(row.label, style.totalSize));
      valueWidth = Math.max(valueWidth, f.widthOfTextAtSize(row.value, style.totalSize));
    }
    const labelX = rightX - valueWidth - style.priceGutter - labelWidth;
    let totalY = bottomY + style.paddingBottom + (totalRows.length - 1) * style.totalLineHeight;

    for (const row of totalRows) {
      const f = row.bold ? fonts.bold : fonts.regular;
      page.drawText(row.label, {
        x: labelX,
        y: totalY,
        size: style.totalSize,
        font: f,
        color: BLACK,
      });
      drawRightAlignedText(page, row.value, rightX, totalY, f, style.totalSize);
      totalY -= style.totalLineHeight;
    }
  }
}

export async function generateInvoicePdf(data: InvoicePdfData): Promise<Uint8Array> {
  const { doc, fonts } = await createConfiguredDoc();
  const margin = 36;
  const boxWidth = LETTER_WIDTH - margin * 2;
  const maxBoxHeight = LETTER_HEIGHT - margin * 2;
  const minBoxHeight = 420;
  const style = INDIVIDUAL_STYLE;

  const { prepared, totalRows } = prepareItemsAndLayout(data, fonts, boxWidth, style);
  const firstHeader = headerBlockHeight(data, fonts, boxWidth, style, false);
  const contHeader = headerBlockHeight(data, fonts, boxWidth, style, true);
  const totalsHeight = totalsBlockHeight(totalRows, style);

  const chunks: PreparedItem[][] = [];
  let idx = 0;

  while (idx < prepared.length || chunks.length === 0) {
    const isFirst = chunks.length === 0;
    const headerH = isFirst ? firstHeader.height : contHeader.height;
    const availableForItemsOnly = maxBoxHeight - headerH - style.paddingBottom;
    const availableWithTotals = maxBoxHeight - headerH - totalsHeight;

    let usedH = 0;
    const chunk: PreparedItem[] = [];
    while (idx < prepared.length) {
      const nextItem = prepared[idx]!;
      const nextH = itemHeight(nextItem, style);
      const isLastAfterThis = idx + 1 === prepared.length;
      const limit = isLastAfterThis ? availableWithTotals : availableForItemsOnly;
      if (chunk.length === 0 || usedH + nextH <= limit) {
        chunk.push(nextItem);
        usedH += nextH;
        idx += 1;
      } else {
        break;
      }
    }

    chunks.push(chunk);
    if (idx >= prepared.length) {
      const lastItemsH = chunk.reduce((acc, it) => acc + itemHeight(it, style), 0);
      const lastHeaderH = chunks.length === 1 ? firstHeader.height : contHeader.height;
      if (lastHeaderH + lastItemsH + totalsHeight > maxBoxHeight) {
        chunks.push([]);
      }
      break;
    }
  }

  for (let p = 0; p < chunks.length; p += 1) {
    const page = doc.addPage([LETTER_WIDTH, LETTER_HEIGHT]);
    const isFirst = p === 0;
    const isLast = p === chunks.length - 1;
    const chunk = chunks[p]!;
    const headerInfo = isFirst ? firstHeader : contHeader;
    const itemsH = chunk.reduce((acc, it) => acc + itemHeight(it, style), 0);
    const contentHeight = headerInfo.height + itemsH + (isLast ? totalsHeight : style.paddingBottom);
    const boxHeight = Math.min(
      maxBoxHeight,
      chunks.length === 1 ? Math.max(minBoxHeight, contentHeight) : maxBoxHeight,
    );

    drawInvoiceSection(
      page,
      fonts,
      data,
      chunk,
      isLast ? totalRows : null,
      headerInfo.nameLines,
      {
        x: margin,
        topY: LETTER_HEIGHT - margin,
        width: boxWidth,
        height: boxHeight,
      },
      style,
      !isFirst,
    );
  }

  return doc.save();
}

export async function generateBatchInvoicesPdf(invoices: InvoicePdfData[]): Promise<Uint8Array> {
  const { doc, fonts } = await createConfiguredDoc();
  if (invoices.length === 0) {
    doc.addPage([LETTER_WIDTH, LETTER_HEIGHT]);
    return doc.save();
  }

  const margin = 20;
  const cellWidth = (LETTER_WIDTH - margin * 2) / 2;
  const quarterHeight = (LETTER_HEIGHT - margin * 2) / 2;
  const halfPageHeight = LETTER_HEIGHT - margin * 2;
  const style = BATCH_STYLE;

  interface PageSlots {
    page: PDFPage;
    occupied: [[boolean, boolean], [boolean, boolean]];
  }

  const pages: PageSlots[] = [];

  const addBatchPage = (): PageSlots => {
    const slotPage: PageSlots = {
      page: doc.addPage([LETTER_WIDTH, LETTER_HEIGHT]),
      occupied: [
        [false, false],
        [false, false],
      ],
    };
    pages.push(slotPage);
    return slotPage;
  };

  const nextQuarterSlot = (): { page: PDFPage; col: number; row: number } => {
    for (const entry of pages) {
      for (let row = 0; row < 2; row += 1) {
        for (let col = 0; col < 2; col += 1) {
          if (!entry.occupied[col]![row]) {
            entry.occupied[col]![row] = true;
            return { page: entry.page, col, row };
          }
        }
      }
    }
    const created = addBatchPage();
    created.occupied[0][0] = true;
    return { page: created.page, col: 0, row: 0 };
  };

  const nextHalfColumn = (): { page: PDFPage; col: number } => {
    for (const entry of pages) {
      for (let col = 0; col < 2; col += 1) {
        if (!entry.occupied[col]![0] && !entry.occupied[col]![1]) {
          entry.occupied[col]![0] = true;
          entry.occupied[col]![1] = true;
          return { page: entry.page, col };
        }
      }
    }
    const created = addBatchPage();
    created.occupied[0][0] = true;
    created.occupied[0][1] = true;
    return { page: created.page, col: 0 };
  };

  for (const inv of invoices) {
    const { prepared, totalRows } = prepareItemsAndLayout(inv, fonts, cellWidth, style);
    const firstHeader = headerBlockHeight(inv, fonts, cellWidth, style, false);
    const contHeader = headerBlockHeight(inv, fonts, cellWidth, style, true);
    const totalsHeight = totalsBlockHeight(totalRows, style);
    const totalItemsH = prepared.reduce((acc, it) => acc + itemHeight(it, style), 0);

    if (firstHeader.height + totalItemsH + totalsHeight <= quarterHeight) {
      const slot = nextQuarterSlot();
      const x = margin + slot.col * cellWidth;
      const topY = LETTER_HEIGHT - margin - slot.row * quarterHeight;

      drawInvoiceSection(
        slot.page,
        fonts,
        inv,
        prepared,
        totalRows,
        firstHeader.nameLines,
        {
          x,
          topY,
          width: cellWidth,
          height: quarterHeight,
        },
        style,
        false,
      );
      continue;
    }

    const chunks: PreparedItem[][] = [];
    let idx = 0;
    while (idx < prepared.length || chunks.length === 0) {
      const isFirst = chunks.length === 0;
      const headerH = isFirst ? firstHeader.height : contHeader.height;
      const availableForItemsOnly = halfPageHeight - headerH - style.paddingBottom;
      const availableWithTotals = halfPageHeight - headerH - totalsHeight;

      let usedH = 0;
      const chunk: PreparedItem[] = [];
      while (idx < prepared.length) {
        const nextItem = prepared[idx]!;
        const nextH = itemHeight(nextItem, style);
        const isLastAfterThis = idx + 1 === prepared.length;
        const limit = isLastAfterThis ? availableWithTotals : availableForItemsOnly;
        if (chunk.length === 0 || usedH + nextH <= limit) {
          chunk.push(nextItem);
          usedH += nextH;
          idx += 1;
        } else {
          break;
        }
      }

      chunks.push(chunk);
      if (idx >= prepared.length) {
        const lastItemsH = chunk.reduce((acc, it) => acc + itemHeight(it, style), 0);
        const lastHeaderH = chunks.length === 1 ? firstHeader.height : contHeader.height;
        if (lastHeaderH + lastItemsH + totalsHeight > halfPageHeight) {
          chunks.push([]);
        }
        break;
      }
    }

    for (let c = 0; c < chunks.length; c += 1) {
      const colSlot = nextHalfColumn();
      const isFirst = c === 0;
      const isLast = c === chunks.length - 1;
      const headerInfo = isFirst ? firstHeader : contHeader;
      const x = margin + colSlot.col * cellWidth;

      drawInvoiceSection(
        colSlot.page,
        fonts,
        inv,
        chunks[c]!,
        isLast ? totalRows : null,
        headerInfo.nameLines,
        {
          x,
          topY: LETTER_HEIGHT - margin,
          width: cellWidth,
          height: halfPageHeight,
        },
        style,
        !isFirst,
      );
    }
  }

  return doc.save();
}
