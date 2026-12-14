import { Files } from "files-sdk";
import { bunS3 } from "files-sdk/bun-s3";

export const files = new Files({
  adapter: bunS3({
    bucket: process.env.R2_BUCKET_NAME!,
    region: "auto",
    endpoint: `https://${process.env.R2_ACCOUNT_ID}.r2.cloudflarestorage.com`,
    accessKeyId: process.env.R2_ACCESS_KEY_ID!,
    secretAccessKey: process.env.R2_SECRET_ACCESS_KEY!,
  }),
});
