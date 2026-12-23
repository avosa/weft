# The Vite plugin

```ts
// vite.config.ts
import weft from '@weft/vite'

export default defineConfig({
  plugins: [vue(), weft()],
})
```

For Nuxt, the same plugin through `nuxt.config.ts`:

```ts
export default defineNuxtConfig({
  vite: { plugins: [weft()] },
})
```

It finds `weft.config` by walking up from the Vite root, generates on build, watches the shared
sources in development, and prints Weft's own diagnostics rather than summarising them.
