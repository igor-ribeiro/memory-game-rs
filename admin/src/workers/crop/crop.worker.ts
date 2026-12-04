import { UpdateSpec } from "dexie";
import { SPRITE_SIZE } from "../../config";
import { CropEntity, db, FileEntity } from "../../db";
import { invariant } from "../../utils";
import { generateCropFromImage, generateThemeCropsRequest } from "./message";

const c = new OffscreenCanvas(SPRITE_SIZE, SPRITE_SIZE);
const ctx = c.getContext("2d");

async function generateCrop(
  crop: CropEntity,
  image: ImageBitmap,
): Promise<Blob> {
  invariant(ctx, "MISSING_2D_CONTEXT");
  ctx.clearRect(0, 0, c.width, c.height);
  ctx.drawImage(
    image,

    crop.offsetX,
    crop.offsetY,
    SPRITE_SIZE,
    SPRITE_SIZE,

    0,
    0,
    SPRITE_SIZE,
    SPRITE_SIZE,
  );

  return c.convertToBlob({
    type: "image/jpeg",
    quality: 1,
  });
}

self.addEventListener("message", async (e) => {
  if (e.data.type === "generate-theme-crops/request") {
    const data = generateThemeCropsRequest.parse(e.data);
    const theme = await db.themes.get(data.themeId);
    invariant(theme, "THEME_NOT_FOUND");

    const crops = await db.crops
      .where("themeId")
      .equals(data.themeId)
      .toArray();

    const imageIds = crops.map((c) => c.fileImageId);
    const images = await db.files.bulkGet(imageIds);

    const imagesById: Record<
      number,
      FileEntity & {
        bitmap: ImageBitmap;
      }
    > = {};

    for (const image of images) {
      if (!image) continue;
      imagesById[image.id] = {
        ...image,
        bitmap: await createImageBitmap(image.blob),
      };
    }

    const imagesToUpdate: { key: number; changes: UpdateSpec<FileEntity> }[] =
      [];

    for (const crop of crops) {
      const image = imagesById[crop.fileImageId];
      if (!image) continue;

      const blob = await generateCrop(crop, image.bitmap);

      imagesToUpdate.push({
        key: crop.fileCropId,
        changes: {
          blob,
          updatedAt: new Date(),
        },
      });
    }

    await db.files.bulkUpdate(imagesToUpdate);
  }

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
