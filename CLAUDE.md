# Sacred Geometry: agent notes

- Package `sacred`; GAM app name `gam::APP_NAME_SACRED` (manifest key `sacred`, context name "Sacred Geometry"); xous-names server `_Sacred Geometry_`.
- `core/` (`sacred-core`) holds the ten figures (`figures`: strokes in the order they are drawn, shapes for the ink), the Fibonacci tiling (`spiral`), the tools and the `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- Two shapes must not share an edge unless both are exact: rounding leaves stray dots in the ink.
- Trig is `precursor_appkit_core::fixed`; never add a local sine table.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, pump while something is drawn or will be, whole picture as runs of dots.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
