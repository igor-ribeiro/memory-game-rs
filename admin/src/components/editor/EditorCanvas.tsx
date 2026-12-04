import { useSuspendingLiveQuery } from "dexie-react-hooks";
import {
  atom,
  PrimitiveAtom,
  useAtomValue,
  useSetAtom,
  WritableAtom,
} from "jotai";
import { useCallback, useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router";
import { SPRITE_SIZE } from "../../config";
import { CropEntity, db, FileEntity, ThemeEntity } from "../../db";
import DeleteIcon from "../../icons/delete.svg?react";
import DropIcon from "../../icons/drop.svg?react";
import { invariant } from "../../utils";
import { updateCropFile } from "../../workers/crop/crop";
import { Button } from "../Button";
import { UploadFiles } from "./UploadFiles";
import { useSpriteWorker } from "../../workers/sprite/sprite";

type CacheAtoms = {
  value: PrimitiveAtom<Controls> & { init: Controls };
  set: WritableAtom<null, [update: Partial<Controls>], void> & {
    init: null;
  };
};

type Controls = Pick<CropEntity, "scale" | "offsetX" | "offsetY">;

const CACHE_CAPACITY = 5;
const cache: Map<string, CacheAtoms> = new Map();

function createControlsAtom(cropId: number, controls?: Controls) {
  const cacheKey = String(cropId);

  if (cache.has(cacheKey)) {
    return cache.get(cacheKey)!;
  }

  const valueAtom = atom(
    controls ?? {
      scale: 0,
      offsetY: 0,
      offsetX: 0,
    },
  );

  const updateAtom = atom(null, (_get, set, update: Partial<Controls>) => {
    set(valueAtom, (controls) => ({
      ...controls,
      ...update,
    }));

    db.crops.update(cropId, {
      ...update,
      updatedAt: new Date(),
    });
  });
  const atoms: CacheAtoms = { value: valueAtom, set: updateAtom };
  const ids = Array.from(cache.keys());
  if (ids.length === CACHE_CAPACITY) {
    cache.delete(ids[0]);
  }
  cache.set(cacheKey, atoms);
  return atoms;
}

function useControls(cropId: number, initial?: Controls) {
  const atoms = createControlsAtom(cropId, initial);
  return [useAtomValue(atoms.value), useSetAtom(atoms.set)] as const;
}

function useControlsValue(cropId: number, initial?: Controls) {
  const atoms = createControlsAtom(cropId, initial);
  return useAtomValue(atoms.value);
}

export function Canvas({ crop }: { crop: CropEntity }) {
  const image = useSuspendingLiveQuery(
    () => db.files.get(crop.fileImageId),
    ["file-image", crop.fileImageId],
  );
  invariant(image, "FILE_NOT_FOUND");

  const controls = useControlsValue(crop.id, {
    scale: crop.scale,
    offsetX: crop.offsetX,
    offsetY: crop.offsetY,
  });
  const canvasRef = useRef<HTMLCanvasElement | undefined>(undefined);
  const ctxRef = useRef<CanvasRenderingContext2D | undefined>(undefined);
  const timeout = useRef(0);
  const [bitmap, setBitmap] = useState<ImageBitmap | null>(null);
  const sprite = useSpriteWorker();

  useEffect(() => {
    createImageBitmap(image.blob).then(setBitmap);
  }, [image.blob]);

  useEffect(() => {
    if (!bitmap) return;

    const ctx = ctxRef.current!;
    const c = canvasRef.current!;

    const w = image.width * controls.scale;
    const h = image.height * controls.scale;
    ctx.clearRect(0, 0, c.width, c.height);
    ctx.drawImage(
      bitmap,
      -controls.offsetX + SPRITE_SIZE / 2,
      -controls.offsetY + SPRITE_SIZE / 2,
      w,
      h,
    );

    const imageData = ctx.getImageData(
      c.width / 2 - SPRITE_SIZE / 2,
      c.height / 2 - SPRITE_SIZE / 2,
      SPRITE_SIZE,
      SPRITE_SIZE,
    );

    if (timeout.current) {
      clearTimeout(timeout.current);
    }

    timeout.current = setTimeout(() => {
      updateCropFile(crop.id, imageData)
        .then(() => sprite.generate(crop.themeId))
        .catch(console.error);
    }, 1000);
  }, [bitmap, image.width, image.height, controls, sprite.generate]);

  return (
    <div className="relative flex w-full flex-1 items-center justify-center">
      <canvas
        key={crop.id}
        className="bg-checker-alt relative border"
        width={SPRITE_SIZE * 2}
        height={SPRITE_SIZE * 2}
        ref={(el) => {
          if (!el) return;
          canvasRef.current = el;
          const ctx = el.getContext("2d", {
            willReadFrequently: true,
          });
          if (!ctx) throw new Error("unable to get canvas context");
          ctxRef.current = ctx;
        }}
      ></canvas>
      <div
        style={{
          width: `${SPRITE_SIZE}px`,
          height: `${SPRITE_SIZE}px`,
        }}
        className="border-accent absolute top-1/2 left-1/2 z-10 aspect-square -translate-x-1/2 -translate-y-1/2 border"
      />

      {image && <CanvasControls crop={crop} image={image} />}
    </div>
  );
}

function CanvasControls({
  crop,
  image,
}: {
  crop: CropEntity;
  image: FileEntity;
}) {
  const [controls, setControls] = useControls(crop.id);
  const navigate = useNavigate();

  const onDelete = useCallback(async () => {
    db.transaction("rw", db.themes, db.crops, db.files, async () => {
      await Promise.all([
        db.crops.delete(crop.id),
        db.files.delete(crop.fileCropId),
      ]);

      const cropsWithSameImage = await db.crops
        .where("fileImageId")
        .equals(image.id)
        .count();
      if (cropsWithSameImage === 0) {
        await db.files.delete(image.id);
      }

      // reorder remaining crops
      const all = db.crops.where("themeId").equals(crop.themeId);

      if ((await all.count()) === 0) {
        const theme = await db.themes.get(crop.themeId);
        invariant(theme, "THEME_NOT_FOUND");
        if (theme.spriteId) {
          await Promise.all([
            db.files.delete(theme.spriteId),
            db.themes.update(theme.id, {
              spriteId: undefined,
            }),
          ]);
        }

        return;
      }

      let order = 0;
      await all.modify((c) => {
        c.order = order++;
      });

      return all.first();
    }).then((next) => {
      if (next) {
        navigate(`/${crop.themeId}/${next.id}`);
      } else {
        navigate(`/${crop.themeId}`);
      }
    });
  }, [crop.id, crop.themeId, image.id]);

  const onDuplicate = useCallback(async () => {
    const id = await db.transaction("rw", db.crops, db.files, async () => {
      const count = await db.crops
        .where("themeId")
        .equals(crop.themeId)
        .count();

      const originalFile = await db.files.get(crop.fileCropId);
      invariant(originalFile, "FILE_NOT_FOUND");

      const fileId = await db.files.add({
        themeId: originalFile.themeId,
        name: `crop-${count}.jpeg`,
        blob: originalFile.blob,
        width: originalFile.width,
        height: originalFile.height,
        createdAt: originalFile.createdAt,
        updatedAt: originalFile.updatedAt,
      });

      return await db.crops.add({
        order: count,
        themeId: crop.themeId,
        fileImageId: crop.fileImageId,
        fileCropId: fileId,
        offsetY: crop.offsetY,
        offsetX: crop.offsetX,
        scale: crop.scale,
        createdAt: crop.createdAt,
        updatedAt: crop.updatedAt,
      });
    });

    navigate(`/${crop.themeId}/${id}`);
  }, [crop.themeId]);

  return (
    <div className="bg-panel absolute top-0 flex h-18 w-full items-center gap-4 border-b px-4">
      <label className="relative inline-flex flex-1 items-center gap-2">
        <span className="absolute top-full block text-sm">
          {controls.scale} ({image.width * controls.scale} &times;{" "}
          {image.height * controls.scale})
        </span>
        <span>Tamanho:</span>
        <input
          type="range"
          className="w-full"
          min={0}
          max={1.5}
          step={0.01}
          value={controls.scale}
          onChange={(e) => setControls({ scale: e.target.valueAsNumber })}
        />
      </label>
      <label className="relative inline-flex flex-1 items-center gap-2">
        <span className="absolute top-full block">{controls.offsetX}</span>
        <span>X:</span>
        <input
          type="range"
          className="w-full"
          min={0}
          max={image.width * controls.scale - SPRITE_SIZE}
          step={1}
          value={controls.offsetX}
          onChange={(e) => setControls({ offsetX: e.target.valueAsNumber })}
        />
      </label>
      <label className="relative inline-flex flex-1 items-center gap-2">
        <span className="absolute top-full block">{controls.offsetY}</span>
        <span>Y:</span>
        <input
          type="range"
          className="w-full"
          min={0}
          max={image.height * controls.scale - SPRITE_SIZE}
          step={1}
          value={controls.offsetY}
          onChange={(e) => setControls({ offsetY: e.target.valueAsNumber })}
        />
      </label>
      <Button onClick={onDuplicate}>Duplicate</Button>
      <Button icon onClick={onDelete}>
        <DeleteIcon />
      </Button>
    </div>
  );
}

export function CanvasEmptyState({ theme }: { theme?: ThemeEntity }) {
  return (
    <div className="relative flex w-full flex-1 items-center justify-center">
      <div
        data-disabled={theme == null}
        className="border-accent bg-bg absolute top-1/2 left-1/2 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center justify-center gap-4 border border-dashed px-12 py-16 text-center data-[disabled=true]:border-transparent"
      >
        <DropIcon />
        <h3 className="text-xl font-bold">Solte as imagens aqui</h3>
        <span className="text-muted text-sm">
          png · jpg · webp — uma imagem por carta
        </span>
        {theme ? (
          <UploadFiles themeId={theme.id}>
            <Button variant="primary">Escolher arquivos</Button>
          </UploadFiles>
        ) : (
          <Button disabled>Escolher arquivos</Button>
        )}
        <span className="text-muted hidden text-sm">
          ou cole da área de transferência · ctrl/⌘ + v
        </span>
      </div>
    </div>
  );
}
