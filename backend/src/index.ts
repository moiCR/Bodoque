import { Hono } from "hono";
import { appAuthMiddleware } from "./middleware/auth";

const app = new Hono();

app.use("*", appAuthMiddleware);

app.get("/", (c) => {
  return c.text("Server On");
});

export default app;
