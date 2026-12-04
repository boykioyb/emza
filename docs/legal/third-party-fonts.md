# Third-party fonts in Emza

Emza embeds two font families through the `rune-theme-opencode` crate (Rune, rev `71add23`, ADR-0026). Both are under the **SIL Open Font License 1.1**: they may be used, embedded and distributed with software, the fonts may not be sold on their own, and the copyright notices and license text must be kept.

| Font | File in the binary | Copyright | License |
|---|---|---|---|
| Inter (variable) | `InterVariable.ttf` | Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter) | SIL OFL 1.1 |
| IBM Plex Mono | `IBMPlexMono-Regular.ttf`, `IBMPlexMono-Medium.ttf` | Copyright © 2017 IBM Corp., Reserved Font Name "Plex" | SIL OFL 1.1 |

The license texts sit next to the fonts in the theme crate (`themes/opencode/assets/fonts/Inter-LICENSE.txt` and `IBMPlexMono-LICENSE.txt`, repo `anomalyco/rune` at the pinned rev). `cargo deny` only scans crate licenses (MIT), not assets, so this file is where they are recorded.

**Release requirement (pending):** the installer must include both license files (for example, in an "About" screen or a `licenses/` directory in the package). M2 has no release package to carry them. Add this requirement to the start of the M5 release checklist.
