import slug from "slug";
import { SPRITE_SIZE } from "../../config";
import { db, FileEntity } from "../../db";
import { invariant } from "../../utils";
import { generateSpriteRequest, generateSpriteResponse } from "./message";

self.addEventListener("message", async (e) => {
  const data = generateSpriteRequest.parse(e.data);

  if (data.type === "generate-sprite/request") {
    const [theme, crops] = await Promise.all([
      db.themes.get(data.themeId),
      db.crops.where("themeId").equals(data.themeId).toArray(),
    ]);
    if (crops.length === 0) {
      self.postMessage(
        generateSpriteResponse.parse({
          type: "generate-sprite/response",
          blob: new Blob([]),
          filename: `empty.jpeg`,
        }),
      );
      return;
    }

    const files = await db.files.bulkGet(crops.map((c) => c.fileCropId));
    const filesById = files.reduce(
      (grouped: Record<number, FileEntity>, file) => {
        if (!file) return grouped;
        grouped[file.id] = file;
        return grouped;
      },
      {},
    );

    invariant(theme, "theme not found");

    const c = new OffscreenCanvas(SPRITE_SIZE * crops.length, SPRITE_SIZE);
    const ctx = c.getContext("2d");
    invariant(ctx, "unable to get 2d context");

    ctx.fillStyle = "black";
    ctx.fillRect(0, 0, c.width, c.height);
    for (let i = 0; i < crops.length; i++) {
      const crop = crops[i];
      const file = filesById[crop.fileCropId];
      const bitmap = await createImageBitmap(file.blob);

      ctx.drawImage(
        bitmap,
        0,
        0,
        bitmap.width,
        bitmap.height,
        SPRITE_SIZE * i,
        0,
        SPRITE_SIZE,
        SPRITE_SIZE,
      );
    }

    const blob = await c.convertToBlob({
      quality: 1,
      type: "image/jpeg",
    });

    const sprite: Pick<FileEntity, "name" | "blob" | "width" | "height"> = {
      name: `theme-${slug(theme.name)}.jpeg`,
      height: c.height,
      width: c.width,
      blob,
    };

    await db.transaction("rw", db.themes, db.files, async () => {
      const theme = await db.themes.get(data.themeId);
      invariant(theme, "THEME_NOT_FOUND");

      if (theme.spriteId) {
        await db.files.update(theme.spriteId, {
          ...sprite,
          updatedAt: new Date(),
        });
      } else {
        const spriteId = await db.files.add({
          ...sprite,
          themeId: theme.id,
          createdAt: new Date(),
          updatedAt: new Date(),
        });
        await db.themes.update(theme.id, {
          spriteId,
        });
      }
    });

    self.postMessage(
      generateSpriteResponse.parse({
        type: "generate-sprite/response",
        blob,
        filename: sprite.name,
      }),
    );
  }
});

self.addEventListener("unhandledrejection", (e) => {
  setTimeout(() => {
    throw e.reason?.message ?? e.reason;
  });
});
