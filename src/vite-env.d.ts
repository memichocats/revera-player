/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_APP_VERSION: string
  readonly VITE_APP_NAME: string
}

interface ImportMeta {
  readonly env: ImportMetaEnv
}

// `export {}` turns this file into a module, which makes the block below a real
// module augmentation. Without it, `declare module 'react'` in a global .d.ts
// is an ambient module declaration that SHADOWS the real @types/react and wipes
// out every export (useState, FC, ...).
export {}

declare module 'react' {
  interface CSSProperties {
    WebkitAppRegion?: 'drag' | 'no-drag'
  }
}