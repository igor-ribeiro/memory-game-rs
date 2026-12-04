import {
  ChangeEvent,
  ReactElement,
  cloneElement,
  useCallback,
  useRef,
} from "react";
import { useNavigate } from "react-router";
import { createCropsFromFiles } from "../../domain/crop";
import { toast } from "../ui/Toast";

const ACCEPTED = ["image/png", "image/jpeg", "image/webp"];

export function UploadFiles({
  themeId,
  children,
}: {
  themeId: number;
  children: ReactElement<{ onClick: Function }>;
}) {
  const inputRef = useRef<HTMLInputElement>(null);
  const navigate = useNavigate();

  async function onSelectFiles(e: ChangeEvent<HTMLInputElement>) {
    let files = e.target.files;
    if (files == null || files.length === 0) {
      toast.add({
        type: "error",
        title: "Nenhuma imagem selecionada",
      });
      return;
    }

    const images: File[] = [];

    for (const file of files) {
      if (ACCEPTED.includes(file.type)) {
        images.push(file);
      }
    }

    // TODO: Upload image
    const cropId = await createCropsFromFiles(themeId, images);
    navigate(`/${themeId}/${cropId}`);
  }

  const onOpenFiles = useCallback(() => {
    inputRef.current?.click();
  }, []);

  return (
    <>
      <input
        type="file"
        className="hidden"
        accept={ACCEPTED.join(",")}
        ref={inputRef}
        onChange={onSelectFiles}
      />
      {cloneElement(children, {
        onClick: onOpenFiles,
      })}
    </>
  );
}
