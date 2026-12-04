import { useSuspendingLiveQuery } from "dexie-react-hooks";
import { SPRITE_SIZE } from "../config";
import { CropEntity, db, FileEntity } from "../db";
import { invariant } from "../utils";
import { getImagesGroupById } from "./image";

export type CropEntityWithFiles = CropEntity & {
  fileCrop: FileEntity;
  fileImage: FileEntity;
};

export async function getCropsWithFile(
  themeId: number,
): Promise<CropEntityWithFiles[]> {
  const crops = await db.crops.where("themeId").equals(themeId).sortBy("order");
  const fileIds = crops.flatMap((c) => [c.fileImageId, c.fileCropId]);
  const files = await db.files.bulkGet(fileIds);
  const filesById = files.reduce(
    (grouped, file) => {
      if (!file) return grouped;
      grouped[file.id] = file;
      return grouped;
    },
    {} as Record<number, FileEntity>,
  );

  return crops.map((crop) => ({
    ...crop,
    fileImage: filesById[crop.fileImageId],
    fileCrop: filesById[crop.fileCropId],
  }));
}

export function useCropsWithFile(themeId: number) {
  return useSuspendingLiveQuery(
    () => getCropsWithFile(themeId),
    ["crops-file", themeId],
  );
}

function getCrops(themeId: number) {
  return db.crops.where("themeId").equals(themeId).sortBy("order");
}

export function useCrops(themeId: number) {
  return useSuspendingLiveQuery(() => getCrops(themeId), ["crops", themeId]);
}

export async function createCropsFromFiles(
  themeId: number,
  uploadedFiles: File[],
): Promise<number> {
  const filesToCreate: Omit<FileEntity, "id">[] = [];

  for (const file of uploadedFiles) {
    const bitmap = await createImageBitmap(file);
    filesToCreate.push({
      name: file.name,
      themeId: themeId,
      height: bitmap.height,
      width: bitmap.width,
      blob: file,
      createdAt: new Date(),
      updatedAt: new Date(),
    });
    bitmap.close();
  }

  const [fileImageIds, order] = await Promise.all([
    db.files.bulkAdd(filesToCreate, { allKeys: true }),
    db.crops.where("themeId").equals(themeId).count(),
  ]);

  const cropFilesToCreate: Omit<FileEntity, "id">[] = [];
  const cropsToCreate: Omit<CropEntity, "id">[] = [];

  const canvas = new OffscreenCanvas(SPRITE_SIZE, SPRITE_SIZE);
  const ctx = canvas.getContext("2d");
  invariant(ctx, "failed to get 2d context");

  for (let i = 0; i < fileImageIds.length; i++) {
    const file = filesToCreate[i];
    const bitmap = await createImageBitmap(file.blob);

    ctx.drawImage(bitmap, 0, 0, bitmap.width, bitmap.height);

    const blob = await canvas.convertToBlob({
      type: "image/jpeg",
      quality: 1,
    });

    ctx.clearRect(0, 0, SPRITE_SIZE, SPRITE_SIZE);

    cropFilesToCreate.push({
      themeId,
      blob,
      height: SPRITE_SIZE,
      width: SPRITE_SIZE,
      name: `crop-${order + i}.jpeg`,
      createdAt: new Date(),
      updatedAt: new Date(),
    });
  }

  const fileCropIds = await db.files.bulkAdd(cropFilesToCreate, {
    allKeys: true,
  });

  for (let i = 0; i < fileCropIds.length; i++) {
    const fileImageId = fileImageIds[i];
    const fileCropId = fileCropIds[i];

    cropsToCreate.push({
      themeId,
      fileImageId,
      fileCropId,
      scale: 1,
      offsetX: 0,
      offsetY: 0,
      order: order + i,
      createdAt: new Date(),
      updatedAt: new Date(),
    });
  }

  return await db.crops.bulkAdd(cropsToCreate);
}
