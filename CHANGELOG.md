# Changelog

## V1.4 · 1.4.0 · Learning Continuity

- Added Resume Last Session for lessons and projects alongside Continue learning.
- Added versioned JSON backups with validation, preview, explicit replacement and rollback on storage failure.
- Preserved V1.3 records and started tracking submitted assessment scores. The 32-lesson requirement, 80% threshold and independent, non-accredited disclaimer remain unchanged.

## V1.3 · 1.3.0

- Added an optional Project Roadmap with nine linked levels, from a single servo to a simulated vision-guided MoveIt 2 pick. Each level has an original diagram, interactive calculations, expandable instructions, examples, troubleshooting, challenges and textbook links.
- Added 36 locally saved project checks, individual completion states and a resume link. All projects remain accessible in any order. The course reset dialog explains which data it clears.
- Preserved the 32 lessons, four 2R lab modes, revision, assessment, bookmarks and certificate criteria. The certificate displays the new app version. No course data migration is needed.
- Kept the four-file Rust/WebAssembly site and updated both loader cache keys. Added Rust and browser regression tests. See [validation and release status](docs/validation.md).
- The local `v1.2` recovery tag points to `d9ef102`, including the previous release verification.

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
