# Desktop typography

- Manrope variable (400–800) carries the wordmark, title and interface copy.
- IBM Plex Mono (500) identifies concise system labels and site origins.
- The Latin subsets (English, Brazilian Portuguese and Spanish) are installed with the app. Vite emits built assets and the Tauri CSP only permits same-origin font loading. The app does not contact a font provider at runtime.

## Redistribution

Both fonts are distributed under the SIL Open Font License 1.1; their original notices are included in `public/licenses/` (shipped into the app's static build).

| Family | Source binary |
| --- | --- |
| [Manrope](https://github.com/googlefonts/manrope) | [Google Fonts Latin WOFF2](https://fonts.gstatic.com/s/manrope/v23/xn7gYHE41ni1AdIRggexSg.woff2) |
| [IBM Plex Mono](https://github.com/IBM/plex) | [Google Fonts Latin WOFF2](https://fonts.gstatic.com/s/ibmplexmono/v23/-F6qfjptAgt5VM-kVkqdyU8n3twJwlBFgg.woff2) |
