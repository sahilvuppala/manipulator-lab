# Changelog

## V1.1 · 1.1.0

- Narrow screens now stack tables with column labels, wrap result buttons and resize matrices, plots and controls. The parameter panel scrolls with the page on phones.
- Pinch to zoom, slide two fingers to pan or focus the canvas for keyboard control. Picking up the IK crosshair off-centre keeps the original grab point.
- Invalid entries restore the previous value with an explanation. Reach warnings show the target radius and geometric bounds. Simulation warnings remain visible when WebGL is unavailable.
- Fixed playback on a blocked IK branch, preserved the selected ±180° representation, and prevented repeated stops from adding duplicate samples.
- Kept keyboard focus through parameter edits, added modal focus handling and honoured reduced motion. Bookmark counts and lesson check marks update immediately.
- Stopped idle animation frame requests and skipped updates to folded results. The four-file GitHub Pages build now requests matching versions of the JS bindings and WASM.

The 2R equations, 480 Hz integration, routes, storage keys, MIT license and deployment workflow are unchanged. See the [validation guide](docs/validation.md) for coverage and limitations.

## V1 · 1.0.0

Initial release of the Rust/WebAssembly manipulator simulator, interactive textbook, exercises and revision tools.
