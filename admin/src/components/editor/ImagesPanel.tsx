import { useEffect, useMemo } from "react";
import { NavLink, useParams } from "react-router";
import { cn } from "tailwind-variants";
import { CropEntityWithFiles } from "../../domain/crop";
import { Button } from "../Button";
import { UploadFiles } from "./UploadFiles";

export function ImagesPanel({
  themeId,
  crops,
}: {
  themeId: number;
  crops: CropEntityWithFiles[];
}) {
  return (
    <div className="space-y-4 p-4">
      <header className="flex items-center justify-between">
        <div className="space-x-2">
          <span className="label">Imagens</span>
          <span className="label">{crops.length}</span>
        </div>
        <UploadFiles themeId={themeId}>
          <Button>+</Button>
        </UploadFiles>
      </header>
      <div className="grid grid-cols-3 gap-2 xl:gap-4">
        {crops.length === 0 ? (
          <ImagesPlaceholder />
        ) : (
          crops.map((crop) => <ImageCard key={crop.id} crop={crop} />)
        )}
      </div>
    </div>
  );
}

function ImageCard({ crop }: { crop: CropEntityWithFiles }) {
  const { themeId } = useParams();
  const url = useMemo(
    () =>
      crop.fileCrop.blob ? window.URL.createObjectURL(crop.fileCrop.blob) : "",
    [crop.fileCrop.blob],
  );

  useEffect(() => {
    return () => window.URL.revokeObjectURL(url);
  }, [url]);

  return (
    <NavLink
      to={`/${themeId}/${crop.id}`}
      className={({ isActive }) =>
        cn(
          "ring-line relative aspect-square w-full bg-contain bg-no-repeat ring",
          isActive && "ring-accent",
        )
      }
      style={{
        backgroundImage: `url(${url})`,
      }}
    >
      {({ isActive }) => (
        <span
          data-active={isActive}
          className="bg-bg data-[active=true]:bg-accent text-line-strong absolute h-fit w-fit px-2"
        >
          {String(crop.order + 1).padStart(2, "0")}
        </span>
      )}
    </NavLink>
  );
}

export function ImagesPanelPlaceholder() {
  return (
    <div className="space-y-4 p-4">
      <header className="flex items-center justify-between">
        <div className="space-x-2">
          <span className="label">Imagens</span>
        </div>
        <Button disabled>+</Button>
      </header>
      <div className="grid grid-cols-3 gap-2 xl:gap-4">
        <ImagesPlaceholder />
      </div>
    </div>
  );
}

function ImagesPlaceholder() {
  return (
    <>
      {Array.from({ length: 6 }).map((_, i) => (
        <div
          key={i}
          className="text-muted/50 aspect-square w-full border border-dashed p-1"
          style={{
            opacity: `${100 - i * 15}%`,
          }}
        >
          <span>{String(i + 1).padStart(2, "0")}</span>
        </div>
      ))}
    </>
  );
}
