import { z } from "zod";

export const uuidParamSchema = z.object({
  id: z.string().uuid(),
});

export const moneySchema = z
  .union([
    z.number(),
    z
      .string()
      .trim()
      .regex(/^\d+(\.\d{1,2})?$/, "Debe ser un monto numérico válido"),
  ])
  .refine((val) => {
    const num = Number(val);
    return Number.isFinite(num) && num >= 0;
  }, "El monto debe ser mayor o igual a 0")
  .transform((val) => Number(val).toFixed(2));

export const isoDateSchema = z
  .string()
  .regex(/^\d{4}-\d{2}-\d{2}$/, "Formato de fecha esperado: YYYY-MM-DD")
  .refine((val) => {
    const parts = val.split("-");
    const year = Number(parts[0]);
    const month = Number(parts[1]);
    const day = Number(parts[2]);
    const dt = new Date(Date.UTC(year, month - 1, day));
    return (
      dt.getUTCFullYear() === year &&
      dt.getUTCMonth() === month - 1 &&
      dt.getUTCDate() === day
    );
  }, "Fecha calendario inválida");

export const latitudeSchema = z.number().finite().min(-90).max(90);
export const longitudeSchema = z.number().finite().min(-180).max(180);

export const listQuerySchema = z.object({
  q: z
    .string()
    .trim()
    .optional()
    .transform((v) => (v && v.length > 0 ? v : undefined)),
  includeInactive: z
    .enum(["true", "false"])
    .optional()
    .transform((v) => v === "true"),
  limit: z.coerce.number().int().min(1).max(100).default(50),
  offset: z.coerce.number().int().min(0).default(0),
});

export function escapeLike(input: string): string {
  return input.replace(/[\\%_]/g, "\\$&");
}
