import Dexie from "dexie";
import slug from "slug";
import { SPRITE_SIZE } from "../config";
import { db, FileEntity } from "../db";
import { invariant } from "../utils";

export async function importTheme(name: string, file: File): Promise<number> {
  const bitmap = await createImageBitmap(file);
  const count = bitmap.width / SPRITE_SIZE;

  const canvas = new OffscreenCanvas(SPRITE_SIZE, SPRITE_SIZE);
  const ctx = canvas.getContext("2d");
  invariant(ctx, "2D_CONTEXT");

  const themeId = await db.transaction(
    "rw",
    db.themes,
    db.files,
    db.crops,
    async () => {
      const themeId = await db.themes.add({
        name,
        createdAt: new Date(),
        updatedAt: new Date(),
      });

      const fileImageId = await db.files.add({
        name: file.name,
        themeId,
        blob: file,
        width: bitmap.width,
        height: bitmap.height,
        createdAt: new Date(),
        updatedAt: new Date(),
      });

      // We only allow sprites to be imported, that's why we already
      // store them raw. We just need to extract the crops out of it.
      const fileSpriteId = await db.files.add({
        name: `theme-${slug(name)}.jpeg`,
        themeId,
        blob: file,
        width: bitmap.width,
        height: bitmap.height,
        createdAt: new Date(),
        updatedAt: new Date(),
      });

      const fileCropsToAdd: Omit<FileEntity, "id">[] = [];
      for (let i = 0; i < count; i++) {
        ctx.clearRect(0, 0, SPRITE_SIZE, SPRITE_SIZE);
        ctx.drawImage(
          bitmap,
          i * SPRITE_SIZE,
          0,
          SPRITE_SIZE,
          SPRITE_SIZE,
          0,
          0,
          SPRITE_SIZE,
          SPRITE_SIZE,
        );

        const blob = await Dexie.waitFor(
          canvas.convertToBlob({
            type: "image/jpeg",
            quality: 1,
          }),
        );

        fileCropsToAdd.push({
          name: `crop-${i}.jpeg`,
          themeId,
          blob,
          width: SPRITE_SIZE,
          height: SPRITE_SIZE,
          createdAt: new Date(),
          updatedAt: new Date(),
        });
      }

      const fileCropIds = await db.files.bulkAdd(fileCropsToAdd, {
        allKeys: true,
      });

      await db.crops.bulkAdd(
        fileCropIds.map((fileCropId, order) => ({
          order,
          themeId,
          fileImageId,
          fileCropId,
          scale: 1,
          offsetX: order * SPRITE_SIZE,
          offsetY: 0,
          createdAt: new Date(),
          updatedAt: new Date(),
        })),
      );

      await db.themes.update(themeId, {
        spriteId: fileSpriteId,
      });

      return themeId;
    },
  );

  bitmap.close();

  return themeId;
}
