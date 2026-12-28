# Changelog

## V1.2 · 1.2.0

- Added Course Completion under Progress with a bar, completed and remaining counts, and links to unfinished lessons. The course still has 32 lessons.
- Added a separate 20-question final assessment with saved drafts, answer explanations and unlimited retakes. A best score of at least 80% passes.
- Completing all lessons and passing the final unlocks a personalized certificate. Preview, download a PDF or print in the browser. The name stays out of storage. Certificates are independently issued, non-accredited and based on browser-local data.
- Preserved V1.1 lesson and bookmark keys, simulator behaviour, WebGL fallback and the four-file GitHub Pages deployment. Reset progress now also clears the assessment and completion date.

See the [validation guide](docs/validation.md) for coverage and limitations.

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
