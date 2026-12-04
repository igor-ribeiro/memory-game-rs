import slug from "slug";
import { SPRITE_SIZE } from "../config";
import { CropEntity, db } from "../db";
import { generateThemeCrops } from "../workers/crop/crop";

export async function importTheme(name: string, file: File): Promise<number> {
  const bitmap = await createImageBitmap(file);
  const count = bitmap.width / SPRITE_SIZE;
  const crops: Omit<CropEntity, "id">[] = [];

  const themeId = await db.transaction(
    "rw",
    db.themes,
    db.files,
    db.crops,
    db.sprites,
    async () => {
      const themeId = await db.themes.add({
        name,
        createdAt: new Date(),
        updatedAt: new Date(),
      });

      const [imageId, spriteId] = await db.files.bulkAdd(
        [
          {
            name: file.name,
            themeId,
            blob: file,
            width: bitmap.width,
            height: bitmap.height,
            createdAt: new Date(),
            updatedAt: new Date(),
          },
          {
            name: `theme-${slug(name)}.jpeg`,
            themeId,
            blob: file,
            width: bitmap.width,
            height: bitmap.height,
            createdAt: new Date(),
            updatedAt: new Date(),
          },
        ],
        { allKeys: true },
      );

      const fileIds = await db.files.bulkAdd(
        Array.from({ length: count }).map((_, i) => ({
          name: `crop-${i}.jpeg`,
          themeId,
          blob: file,
          width: bitmap.width,
          height: bitmap.height,
          createdAt: new Date(),
          updatedAt: new Date(),
        })),
        { allKeys: true },
      );

      for (let i = 0; i < count; i++) {
        crops.push({
          order: i,
          themeId,
          fileImageId: imageId,
          fileCropId: fileIds[i],
          createdAt: new Date(),
          updatedAt: new Date(),
          scale: 1,
          offsetX: i * SPRITE_SIZE,
          offsetY: 0,
        });
      }

      await Promise.all([
        db.crops.bulkAdd(crops),
        db.sprites.add({
          themeId,
          createdAt: new Date(),
          updatedAt: new Date(),
          width: bitmap.width,
          height: bitmap.height,
          fileId: spriteId,
        }),
      ]);

      return themeId;
    },
  );

  generateThemeCrops(themeId);

  return themeId;
}
