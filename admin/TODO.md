- [ ] Only generate crops when data change
      currently we generate crops on mount and on image selection
- [ ] Reorder crops

- [ ] Creating a theme fails on duplicate name (unique index, incl. soft-deleted themes; e.g. second "Sem Nome")
- [ ] Repetition hints: log edits as commands (also gives undo/redo), detect repeated
      tail sequences in the log, offer "Repeat ×N?" to replay them

## Files refactor follow-ups

1. [x] Import stores the full original image in every crop file (`domain/import.ts`)
    each crop file gets `blob: file` with full width/height until the crop worker overwrites it
2. [ ] Crop controls write to the DB on every drag tick (`EditorCanvas.tsx`, `createControlsAtom`)
    each write re-runs `useCropsWithFile`, re-rendering the whole editor
    - [ ] Move `db.crops.update` out of `updateAtom` into the 1s debounce in `Canvas` (before `updateCropFile`)
    - [ ] `ImageCard` reads its own file live: `useLiveQuery(() => db.files.get(crop.fileCropId))`
    - [ ] `EditorCanvas` uses a plain crops live query (no files joined); drop `getCropsWithFile`
          stops loading every original image blob on each re-run
    - [ ] `Canvas` treats its crop as a one-time snapshot (atom cache already does); consider passing only `cropId`
3. [ ] Replace the `sinceUpdateSecs > 3` guard in `crop.worker.ts`
    timestamp hack to skip regenerating on mount; skip the first canvas effect run instead (see first item)
4. [ ] Extract the `filesById` reduce (copied in `domain/crop.ts`, `domain/theme.ts`, `sprite.worker.ts`)
5. [ ] Sprite worker throws if a crop file is missing (`filesById[crop.fileCropId].blob`)
6. [ ] Import names the sprite `theme-<slug>.jpeg` but stores the original upload (may be png/webp)
7. [ ] Duplicated crops keep the original `createdAt`/`updatedAt` (`onDuplicate` in `EditorCanvas.tsx`)
8. [ ] Cleanup: dead `{image && ...}` after `invariant(image)` in `EditorCanvas.tsx`,
      vague `// TODO: Upload image` in `UploadFiles.tsx`, `theme?.` after `invariant(theme)` and unawaited `all.modify` in `onDelete`
9. [ ] Build crop blobs before the transaction in `importTheme` (`controllers/import-theme.ts`)
    drops `Dexie.waitFor` and the Dexie import, keeps the transaction short
