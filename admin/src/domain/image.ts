import { useSuspendingLiveQuery } from "dexie-react-hooks";
import { db } from "../db";

async function getImagesByTheme(themeId: number) {
  return (await db.files.where("themeId").equals(themeId).toArray()) ?? [];
}

export function useGetImages(themeId?: number) {
  return useSuspendingLiveQuery(
    () => (themeId ? getImagesByTheme(themeId) : []),
    ["images-by-theme", themeId],
  );
}
