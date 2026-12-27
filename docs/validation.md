# Validation guide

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
