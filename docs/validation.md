# Validation guide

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
