import { SPRITE_SIZE } from "../../config";
import { db } from "../../db";
import { invariant } from "../../utils";
import { generateCropFromImage } from "./message";

const c = new OffscreenCanvas(SPRITE_SIZE, SPRITE_SIZE);
const ctx = c.getContext("2d");

self.addEventListener("message", async (e) => {
  if (e.data.type === "generate-crop-from-image/request") {
    const data = generateCropFromImage.parse(e.data);

    const crop = await db.crops.get(data.cropId);
    invariant(crop, "CROP_NOT_FOUND");

    const sinceUpdateSecs = (Date.now() - crop.updatedAt.getTime()) / 1000;
    if (sinceUpdateSecs > 3) {
      self.postMessage({
        type: "generate-crop-from-image/response",
      });
      return;
    }

    invariant(ctx, "MISSING_2D_CONTEXT");
    ctx.putImageData(data.imageData, 0, 0);

    const blob = await c.convertToBlob({
      type: "image/jpeg",
      quality: 1,
    });

    await db.files.update(crop.fileCropId, { blob, updatedAt: new Date() });

    self.postMessage({
      type: "generate-crop-from-image/response",
    });
  }
});

self.addEventListener("unhandledrejection", (e) => {
  setTimeout(() => {
    throw e.reason?.message ?? e.reason;
  });
});
