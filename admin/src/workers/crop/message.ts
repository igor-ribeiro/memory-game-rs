import * as z from "zod";

export const generateCropFromImage = z.object({
  type: z.literal("generate-crop-from-image/request"),
  cropId: z.number(),
  imageData: z.instanceof(ImageData),
});

