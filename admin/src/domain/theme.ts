import { useSuspendingLiveQuery } from "dexie-react-hooks";
import { useCallback } from "react";
import { useNavigate } from "react-router";
import { FileEntity, ThemeEntity, db } from "../db";

export type ThemeWithImageCount = ThemeEntity & {
  imagesCount: number;
};

export async function getThemesWithImageCount() {
  const themes = await db.themes.orderBy("updatedAt").reverse().toArray();

  const result: Record<number, ThemeWithImageCount> = {};
  const ids: number[] = [];
  for (const theme of themes) {
    ids.push(theme.id);
    result[theme.id] = {
      ...theme,
      imagesCount: 0,
    };
  }

  await db.crops
    .where("themeId")
    .anyOf(ids)
    .each((image) => {
      if (image.themeId in result) {
        result[image.themeId].imagesCount++;
      }
    });

  return ids.map((id) => result[id]);
}

export type ThemeWithSprite = ThemeEntity & {
  spriteFile?: FileEntity;
};

async function getThemesWithSprite(): Promise<ThemeWithSprite[]> {
  const themes = await db.themes.orderBy("updatedAt").reverse().toArray();
  const fileIds: number[] = [];

  for (const theme of themes) {
    if (!theme.spriteId) continue;
    fileIds.push(theme.spriteId);
  }

  const files = await db.files.bulkGet(fileIds);

  const filesById = files.reduce(
    (grouped, file) => {
      if (!file) return grouped;
      grouped[file.id] = file;
      return grouped;
    },
    {} as Record<string, FileEntity>,
  );

  return themes.map((theme) => ({
    ...theme,
    spriteFile: theme.spriteId ? filesById[theme.spriteId] : undefined,
  }));
}

export function useThemesWithSprite() {
  return useSuspendingLiveQuery(getThemesWithSprite, ["themes-with-sprite"]);
}

export async function getThemeById(id: number) {
  return db.themes.get(id);
}

export function useThemeById(id: number) {
  return useSuspendingLiveQuery(() => getThemeById(id), ["theme", id]);
}

export function useThemes() {
  return useSuspendingLiveQuery(getThemesWithImageCount, ["themes"]);
}

export async function deleteTheme(id: number) {
  await db.transaction(
    "rw",
    db.themes,
    db.crops,
    db.files,
    db.sprites,
    async () => {
      const [cropsToDelete, filesToDelete] = await Promise.all([
        db.crops.where("themeId").equals(id).toArray(),
        db.files.where("themeId").equals(id).toArray(),
      ]);

      return Promise.all([
        db.crops.bulkDelete(cropsToDelete.map((i) => i.id)),
        db.files.bulkDelete(filesToDelete.map((i) => i.id)),
        db.sprites.delete(id),
        db.themes.delete(id),
      ]);
    },
  );
}

async function createTheme(name?: string) {
  return db.themes.add({
    name: name ?? "Sem Nome",
    createdAt: new Date(),
    updatedAt: new Date(),
  });
}

export function useCreateThemeAndOpen() {
  const navigate = useNavigate();

  return useCallback(async (name?: string) => {
    const id = await createTheme(name);
    navigate(`/${id}`);
  }, []);
}

export async function renameTheme(id: number, name: string) {
  await db.themes.update(id, {
    name,
    updatedAt: new Date(),
  });
}
