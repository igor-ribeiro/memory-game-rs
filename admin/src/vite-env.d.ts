/// <reference types="vite/client" />
/// <reference types="vite-plugin-svgr/client" />

interface ViteTypeOptions {}

interface ImportMetaEnv {
  readonly VITE_LLM_API: string;
  readonly VITE_LLM_MODEL: string;
  readonly VITE_LLM_ENABLE: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
