import { Files, FilesError } from "files-sdk";
import { bunS3 } from "files-sdk/bun-s3";

export interface InvoicePdfStorage {
  upload(key: string, bytes: Uint8Array): Promise<void>;
  download(key: string): Promise<Uint8Array | null>;
  delete(key: string): Promise<void>;
}

let cachedFiles: Files | null = null;

function requireEnv(name: string): string {
  const value = process.env[name]?.trim();
  if (!value) {
    throw new Error(`Falta configurar la variable de entorno ${name} para Cloudflare R2`);
  }
  return value;
}

export function getFilesClient(): Files {
  if (!cachedFiles) {
    const accountId = requireEnv("R2_ACCOUNT_ID");
    const bucket = requireEnv("R2_BUCKET_NAME");
    const accessKeyId = requireEnv("R2_ACCESS_KEY_ID");
    const secretAccessKey = requireEnv("R2_SECRET_ACCESS_KEY");

    cachedFiles = new Files({
      adapter: bunS3({
        bucket,
        region: "auto",
        endpoint: `https://${accountId}.r2.cloudflarestorage.com`,
        accessKeyId,
        secretAccessKey,
      }),
    });
  }
  return cachedFiles;
}

export function invoicePdfKey(customerId: string, invoiceNumber: number): string {
  return `invoices/${customerId}/factura-${invoiceNumber}.pdf`;
}

export function batchPdfKey(periodId: string): string {
  return `invoices/batches/lote-${periodId}.pdf`;
}

export const r2InvoicePdfStorage: InvoicePdfStorage = {
  async upload(key, bytes) {
    await getFilesClient().upload(key, bytes, {
      contentType: "application/pdf",
    });
  },

  async download(key) {
    try {
      const stored = await getFilesClient().download(key);
      return new Uint8Array(await stored.arrayBuffer());
    } catch (error) {
      if (error instanceof FilesError && error.code === "NotFound") {
        return null;
      }
      throw error;
    }
  },

  async delete(key) {
    try {
      await getFilesClient().delete(key);
    } catch (error) {
      if (error instanceof FilesError && error.code === "NotFound") {
        return;
      }
      throw error;
    }
  },
};
