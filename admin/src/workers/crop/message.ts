import * as z from "zod";

export const generateThemeCropsRequest = z.object({
  type: z.literal("generate-theme-crops/request"),
  themeId: z.number(),
});

export const generateCropFromImage = z.object({
  type: z.literal("generate-crop-from-image/request"),
  cropId: z.number(),
  imageData: z.instanceof(ImageData),
});

export type GenerateThemeCropsRequest = z.infer<
  typeof generateThemeCropsRequest
>;
