export const SPRITE_SIZE = 200;

export const LLM_ENABLED =
  !["0", "false"].includes(import.meta.env.VITE_LLM_ENABLE) &&
  import.meta.env.VITE_LLM_API &&
  import.meta.env.VITE_LLM_MODEL;
