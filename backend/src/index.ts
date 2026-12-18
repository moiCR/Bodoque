import { Hono } from "hono";
import { appAuthMiddleware } from "./middleware/auth";
import { authRoutes } from "./routes/auth";
import { customerRoutes } from "./routes/customers";
import { dashboardRoutes } from "./routes/dashboard";
import { globalInvoiceRoutes } from "./routes/invoices";
import { periodRoutes } from "./routes/periods";
import { productRoutes } from "./routes/products";

const app = new Hono();

app.use("*", appAuthMiddleware);

app.get("/", (c) => {
  return c.text("Server On");
});

app.route("/auth", authRoutes);
app.route("/dashboard", dashboardRoutes);
app.route("/customers", customerRoutes);
app.route("/invoices", globalInvoiceRoutes);
app.route("/products", productRoutes);
app.route("/periods", periodRoutes);

export default app;
