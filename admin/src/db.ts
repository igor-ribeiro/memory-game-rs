import Dexie, { EntityTable } from "dexie";

export type ThemeEntity = {
  id: number;
  spriteId?: number;
  name: string;
  createdAt: Date;
  updatedAt: Date;
};

export type FileEntity = {
  id: number;
  themeId: number;
  name: string;
  width: number;
  height: number;
  createdAt: Date;
  updatedAt: Date;
  blob: Blob;
};

export type CropEntity = {
  id: number;
  themeId: number;
  fileImageId: number;
  fileCropId: number;
  order: number;
  scale: number;
  offsetX: number;
  offsetY: number;
  createdAt: Date;
  updatedAt: Date;
};

export type SpriteEntity = {
  themeId: number;
  fileId: number;
  width: number;
  height: number;
  createdAt: Date;
  updatedAt: Date;
};

const db = new Dexie("cardsprite") as Dexie & {
  themes: EntityTable<ThemeEntity, "id">;
  files: EntityTable<FileEntity, "id">;
  crops: EntityTable<CropEntity, "id">;
  sprites: EntityTable<SpriteEntity, "themeId">;
};

db.version(13).stores({
  themes: "++id, &name, updatedAt",
  files: "++id, themeId",
  crops: "++id, themeId, fileImageId, order",
  sprites: "themeId",
});

export { db };
