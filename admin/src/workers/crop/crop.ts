import Worker from "./crop.worker?worker";

const worker = new Worker();

export function generateThemeCrops(themeId: number) {
  worker.postMessage({
    type: "generate-theme-crops/request",
    themeId,
  });
}

export async function updateCropFile(
  cropId: number,
  imageData?: ImageData,
): Promise<void> {
  worker.postMessage({
    type: "generate-crop-from-image/request",
    cropId,
    imageData,
  });

  let timeout = 0;
  const controller = new AbortController();

  return Promise.race<void>([
    new Promise((resolve) => {
      worker.addEventListener(
        "message",
        (e) => {
          if (e.data.type === "generate-crop-from-image/response") {
            return resolve();
          }
        },
        {
          signal: controller.signal,
        },
      );
    }),
    new Promise((_, reject) => {
      timeout = setTimeout(() => {
        reject("TIMEOUT");
      }, 3000);
    }),
  ]).finally(() => {
    controller.abort();
    clearTimeout(timeout);
  });
}
