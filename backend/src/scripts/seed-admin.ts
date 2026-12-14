import "dotenv/config";
import { or } from "@prisma/orm-postgres/orm-client";
import { hashPassword } from "../lib/password";
import { db } from "../prisma/db";

const email = process.env.ADMIN_EMAIL?.trim().toLowerCase();
const username = process.env.ADMIN_USERNAME?.trim();
const password = process.env.ADMIN_PASSWORD;
const name = process.env.ADMIN_NAME?.trim() || null;
const lastname = process.env.ADMIN_LASTNAME?.trim() || null;

if (!email || !username || !password || password.length < 8) {
  console.error(
    "Uso: ADMIN_EMAIL=admin@ejemplo.com ADMIN_USERNAME=admin ADMIN_PASSWORD=******** bun run seed:admin",
  );
  console.error(
    "Asegúrate de definir ADMIN_EMAIL, ADMIN_USERNAME y ADMIN_PASSWORD (mínimo 8 caracteres).",
  );
  process.exit(1);
}

try {
  const existing = await db.orm.public.User.select("id", "email", "username")
    .where((u) => or(u.email.eq(email), u.username.eq(username)))
    .first();

  if (existing) {
    console.log(
      `El usuario ya existe (id=${existing.id}, username=${existing.username}, email=${existing.email}).`,
    );
  } else {
    const passwordHash = await hashPassword(password);
    const created = await db.orm.public.User.create({
      email,
      username,
      passwordHash,
      name,
      lastname,
      role: "admin",
    });

    console.log(
      `Admin creado correctamente: id=${created.id}, username=${created.username}, email=${created.email}`,
    );
  }
} finally {
  await db.close();
}
