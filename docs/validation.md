# Validation guide

## V1.3 release checks

The local recovery tag `v1.2` identifies commit `d9ef102`. To inspect it independently, use `git worktree add --detach ../manipulator-lab-v1.2 v1.2`. The previous Pages snapshot is recorded below. [GitHub Pages deployment 52599408358](https://github.com/sahilvuppala/manipulator-lab/actions/runs/52599408358) published snapshot `bbcfa70` from source `e7d9948`. All four public assets returned HTTP 200 with the expected media types and matched the release build byte for byte. Live Chrome checks passed for the [Project Roadmap](https://sahilvuppala.github.io/manipulator-lab/#roadmap), saved checks, course isolation, assessment, certificate PDF and print, the 2R lab, all 32 lesson views, revision and 12 numerical exercises.

### Build and app checks

- Passed `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings`.
- The non-publishing `./scripts/release.ps1` passed all 27 native tests and packaged the release with wasm-bindgen 0.2.106. Both test binaries also compiled with `cargo test --locked --target wasm32-unknown-unknown --no-run`. Chrome exercised the actual release WASM. The four static files total 445,448 bytes.
- Chrome 159 on Windows passed the project and completion suites. The roadmap scan covers all nine guides with 31 expanded steps at 15 widths from 320 to 1440 CSS px. It exercises keyboard controls, deep links, prerequisite-free capstone access, all 36 checklist bits, unchecking, reload, malformed storage, course reset isolation and certificate gating.
- Simulator and revision smoke checks passed for FK, IK branches, unreachable points, Jacobian singularities, gravity compensation, dynamics playback, plots, orbit, pan, touch emulation, mobile navigation, WebGL fallback, all 32 lesson views and their quiz controls, lesson feedback, bookmarks and 12 numerical exercises. Layout scans found no overflow in the four modes, lessons or seven revision views at 320, 390, 768, 820, 1024 and 1440 px. The final assessment retained drafts and best scores. Certificate name validation, download and print passed.

To repeat the release browser suites, serve dist as described in the README. Use Chrome and Node with Playwright available. These scripts use disposable browser profiles.

```sh
node tests/roadmap.cjs http://127.0.0.1:8080/
node tests/completion.cjs http://127.0.0.1:8080/
```

### Project examples and limits

- Compiled the servo, ADC, single-joint and two-joint variants for `arduino:avr:uno` with Arduino CLI 1.6.1, AVR 1.8.8 and Servo 1.3.0. No hardware was connected. Physical current capacity, wiring and travel require checks against the chosen components.
- Executed the Python FK, IK and feedback examples. FK gave (0.866, 1.500) m. IK returned (90°, −90°) and (0°, 90°). At 1 s the feedback model measured 85.24° against a 90° reference and settled within 0.1° at 3 s.
- OpenCV recovered (210, 95) px and (0.100, 0.050) m. The capstone conversion gave world XY (0.500, −0.250) m. A 10 px shift changed x by 0.020 m. Empty and out-of-patch images stopped the handoff.
- Expanded both robot models with Xacro 2.2.0, parsed the controller YAML, checked joint names and parsed the Python launch fragment. Reviewed the Jazzy, Gazebo and MoveIt interfaces against the resources linked in each guide. A full ROS 2 installation, RViz, Gazebo physics and MoveIt execution were unavailable on this Windows host. For integration testing on Ubuntu, verify the RViz TF tree, active controllers, 0.6 rad measured shoulder goal, obstacle rejection and simulated attachment and release in levels 7–9.
- Checked 26 distinct external resources through HTTP or the web reader. OpenCV rejected automated HTTP requests but its tutorials loaded in the reader. Two ROS documentation pages used bot checks, so the guide includes verified links to the matching Jazzy source files as well.

## V1.2 release checks

[Pages deployment 5](https://github.com/sahilvuppala/manipulator-lab/actions/runs/52334002748) published [snapshot 2b4dbae](https://github.com/sahilvuppala/manipulator-lab/commit/2b4dbae) from [source 68be5ad](https://github.com/sahilvuppala/manipulator-lab/commit/68be5ad). The [live course](https://sahilvuppala.github.io/manipulator-lab/#completion) returned HTTP 200 with the expected media types and byte-for-byte matches for the root HTML, icon, versioned JS and WASM. The four assets totalled 383,109 bytes including 336,759 bytes of WASM. The existing browser regressions and the completion checks below passed again on Pages. The downloaded PDF and Chrome print output each contained one A4 landscape page.

The V1.1 baseline passed all 20 Rust tests. V1.2 passed `cargo fmt --check`, native Clippy with all targets, WASM Clippy (both with warnings denied), and `./scripts/release.ps1`. All 24 tests passed, including the 14 analytical checks. The new tests cover every possible score, each of the 32 required bits, draft and result round trips, malformed data, retakes, stable completion dates and Unicode name handling.

Chrome 159.0.8154.113 on Windows ran the existing simulator, textbook, revision, touch and WebGL fallback regression checks locally. The overflow scan covered four modes, their result tabs, all 32 lessons and seven revision routes at 320, 390, 768, 820, 1024 and 1440 CSS px. Preloaded V1 progress and bookmarks remained readable.

### Reproduce the V1.2 browser checks

Build and serve `dist/` as described in the README. With Chrome installed and Playwright available to Node, run the following from the repository root. The test creates a disposable profile. No test dependencies are shipped.

```sh
node tests/completion.cjs http://127.0.0.1:8080/
node tests/completion.cjs https://sahilvuppala.github.io/manipulator-lab/
pdfinfo target/certificate.pdf
pdfinfo target/print.pdf
pdftoppm -singlefile -scale-to 1200 -png target/certificate.pdf target/download
pdftoppm -singlefile -scale-to 1200 -png target/print.pdf target/print
```

| Check | Observed locally |
| --- | --- |
| Progress | Fresh profile showed 32 unfinished links. A V1.1 record with 31 completed left only the missing lesson. Its link opened the bookmarked lesson. |
| Final | A draft survived reload. Missing answers blocked submission and focused the first gap. 15/20 failed and 16/20 passed. A subsequent 0/20 preserved 80%. Explanations appeared for all 20 questions. |
| Certificate | Direct navigation stayed locked with only one requirement met. Both orders unlocked, including a 100% retake. Reset removed eligibility. |
| Privacy | Blank, markup, email-like and overlong entries were rejected. A 60-character name rendered. Editing invalidated the preview. A spaced Unicode name normalized correctly, stayed out of storage and disappeared on reload. Preview, download and print issued no network requests. |
| Layout | Completion, questions, review and certificate had no detected horizontal overflow or header overlap at 320, 390, 768, 801, 820, 940, 1024, 1101 and 1440 CSS px. |
| PDF | Poppler rendered the download and Chrome print output as single landscape A4 pages. Inspect both for the border, arm, course and learner names, date, best score, version, URL and independent, non-accredited, browser-local notice. |

The PDF contains a high-resolution image. Font coverage depends on the device. The preview has a text alternative. Physical printers, mobile hardware, other browser engines and assistive technology were not tested. The browser-local record is editable and supplies no proof of identity or external verification.

## V1.1 release checks

[GitHub Pages deployment 4](https://github.com/sahilvuppala/manipulator-lab/actions/runs/52327102926) published [static snapshot 0f0b82b](https://github.com/sahilvuppala/manipulator-lab/commit/0f0b82b) built from [source 2d715ba](https://github.com/sahilvuppala/manipulator-lab/commit/2d715ba). The [public lab](https://sahilvuppala.github.io/manipulator-lab/) returned HTTP 200 for HTML, versioned JS, versioned WASM and the SVG icon. All four media types were correct and each response matched its local release file byte for byte. The Chrome checks below passed both locally and on Pages.

Before editing, the live V1 site was inspected at 1440, 768 and 320 CSS pixels. At 320 px the result tabs needed 310 px inside a 216 px row. The original 15 Rust tests passed.

The local V1.1 release build passed `cargo fmt --check`, native and WASM Clippy with warnings denied, and `./scripts/release.ps1`. All 20 Rust tests passed (6 unit and 14 analytical). The four generated assets totalled 322,749 bytes, including 285,159 bytes of WASM.

Headless Chrome 159.0.8154.113 on Windows used a disposable profile and the repository subpath. The checks used browser automation outside the shipped app.

| Coverage | Result |
| --- | --- |
| Layout | Checked the four lab modes and their result tabs, 32 lessons and seven revision routes at 320, 390, 768, 820, 1024 and 1440 CSS px. No horizontal overflow was detected in the document or measured UI panels. Inspected narrow matrices, torque rows, plots and warnings visually. |
| Interaction | Passed mouse orbit, pan, zoom, reset, expansion, IK dragging, an off-centre touch drag, two-finger zoom and pan, keyboard camera controls, slider focus, invalid values, Escape and dialog focus return. |
| Simulation | Passed FK and DH readouts, IK branches and limits, singularity and reach warnings, gravity balance, step, play, rewind, plots and signed torque bars. |
| Learning | Visited every lesson, changed mechanism and DH controls, checked quiz feedback and all 12 numerical answers, and exercised viva, bookmarks, reload and reset. A profile seeded with V1 completion and bookmark values displayed the expected counts and saved lesson. |
| Rendering | No further animation frames were requested over a 350 ms idle interval. Reduced motion removed button transitions. With WebGL disabled, readings, IK warnings, stepping and numerical exercises still worked. |

Phone and tablet coverage used emulated viewports and touch input. No physical mobile devices, Safari/WebKit, Firefox, assistive technology or hardware performance benchmarks were tested. The overflow scan covers the tested states and sizes, not every possible input or browser font.

### Additional checks to repeat

1. In IK with default links, enter (1, 1) m, select elbow up, set the elbow maximum to 0° and select elbow down. Step must leave time at 0.00 s with the limit warning. Switch back and step to 0.02 s (rounded).
2. In Front view, press 9 px right of the crosshair centre and drag 24 px left and 10 px down. Check that the crosshair moves by the same displacement. Pinch while moving the midpoint and confirm the target coordinates stay fixed.
3. Enter 999° for the shoulder. Confirm restoration and inline feedback, then enter 0°, Tab to the slider and press Right. Check 0.1°. Fold the plots, step and reopen them. Check that the newest sample appears.
4. In a clean browser after deployment, compare HTTP status, media types and bytes of all four Pages assets with `dist/`. Repeat the browser sequence below against the deployed URL.

## Published V1 check

The release built from `f0ef68a` was checked on [GitHub Pages](https://sahilvuppala.github.io/manipulator-lab/) in a clean headless Chrome 159 profile after [deployment 2](https://github.com/sahilvuppala/manipulator-lab/actions/runs/52158729866). The HTML, SVG icon, generated bindings and WASM all returned HTTP 200 with correct media types and byte-for-byte matches to the local build. The WASM was 271,308 bytes. The four assets totalled 304,748 bytes before transport compression.

The automated browser run exercised the four lab modes, 32 lesson routes, seven revision views, all 12 numerical answers, saved and cleared progress, target dragging, camera movement, narrow layout, emulated touch navigation and unavailable WebGL. Mobile emulation used a 390 × 844 viewport. Physical mobile devices and other browser engines have not been tested.

## Native checks

Run `cargo test --locked` to exercise the same engine compiled into the browser. All model calculations use SI units.

| Check | Expected result |
| --- | --- |
| Unit links at (0°, 90°) | Tool (1, 1) m, orientation 90°, det J = 1 m² |
| Unit links at target (1, 1) m | (90°, −90°) and (0°, 90°) |
| Default 1.2 m and 1 m links | Unrestricted radii 0.2 through 2.2 m |
| Horizontal uniform rods of 1 m, 1 kg each | Holding torques (19.62, 4.905) N·m at g = 9.81 m/s² |
| Same rods with 2 kg payload | Holding torques (58.86, 24.525) N·m |
| Joint rates (2, 3) rad/s with h = 0.5 kg·m² | Velocity terms (−10.5, 2) N·m |
| Links 0.75 and 1.25 m at (0.5, 0) m | Both solutions fold, with Jacobian columns (0, 0.5) and (0, 1.25) |
| Point payload m at the tip | Added mass matrix m JᵀJ and holding torque Jᵀ(0, mg) |
| Excessive drive from rest on unit rods | Speed guard rejects the step |

The suite checks the FK and IK round trip and a centred finite difference of the Jacobian on a 61 × 61 grid. The independent force and moment recursion is compared with the mass-matrix equation on a 41 × 41 grid. The free-swing test bounds energy error by 10⁻⁶ J over 24,000 integration steps for the specified initial state. This is a regression test for one trajectory, not a universal error bound.

## Browser regression sequence

1. Open the repository subpath in a clean browser profile. Check for a rendered arm, readable labels and an enabled perspective camera. Orbit, pan, zoom, fit and expand. Check that toggling all four overlays preserves the numeric pose.
2. Enter the first example above. Inspect the two DH rows and the 48 entries across the three homogeneous transforms. Change link length and check the last column against the tip.
3. In inverse mode switch elbows and drag the target in front view. Exceed maximum reach and verify the warning. Test the straight-arm singularity and restrict the elbow to exclude the chosen branch.
4. Use gravity balance in applied mode, step and play. Verify unchanged angles, rewind, change the applied torque and check that the arm moves. Inspect all six motion plots and both torque breakdowns.
5. Visit every lesson in sequence without a reload. Change each conceptual model. Vary the first DH offset and twist and check the matrices and frames. Confirm the browser keeps a single graphics context.
6. Submit a wrong and a correct response. Bookmark, reload, check saved progress and follow the bookmark. Try the viva and numerical exercises. Reset progress in a disposable test profile.
7. Repeat navigation at a narrow viewport, then try a profile with WebGL unavailable. Confirm the graphics warning and numerical controls.
8. Repeat on GitHub Pages. Check that the loader, JS bindings, WASM and icon resolve under the repository path.
