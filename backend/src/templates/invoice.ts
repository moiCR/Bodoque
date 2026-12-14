export interface InvoiceItem {
  quantity: number;
  description: string;
  productCode?: string | null;
  variantLabel?: string | null;
  note?: string | null;
  unitPrice: string | number;
  lineTotal: string | number;
}

export interface InvoiceData {
  invoiceNumber: number;
  customerName: string;
  issueDate: string;
  dueDate: string;
  items: InvoiceItem[];
  subtotal: string | number;
  shippingCost: string | number;
  discount: string | number;
  total: string | number;
  notes?: string | null;
}
