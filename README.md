# Manipulator Lab V1.4

[Open the interactive lab](https://sahilvuppala.github.io/manipulator-lab/) · [Start the textbook](https://sahilvuppala.github.io/manipulator-lab/#learn0) · [Practise numericals](https://sahilvuppala.github.io/manipulator-lab/#review6)

**Robotic Manipulators: Kinematics and Dynamics** is an independent interactive robotics course with 32 lessons, a textbook and a 3D two-link manipulator lab. Explore a pose, predict what a joint will do, and compare the prediction with the live mathematics. The app runs locally in Rust compiled to WebAssembly. It needs no account, server-side computation or external assets.

## V1.4 · Learning Continuity

**Continue learning** opens the first unfinished lesson. **Resume Last Session** appears in the sidebar after you visit a lesson or project. It returns to that page even if you left without completing anything. On small screens open the menu to see both actions.

Under **Progress**, choose **Export Progress** to download a local JSON backup. Use **Import Progress** to review a file, then cancel or choose **Replace Progress**. Replacement overwrites the local course record, project checklists and last location. Export the current record first if you might need it later. Files stay on your device.

Format `manipulator-lab-progress` version 1 includes 32-bit completion and bookmark masks, a 36-bit project mask, the current answers, submitted scores, best score, completion date and last route. Imports accept up to 1 MiB. V1.3 retained only the latest answers and best score, so earlier attempts cannot be reconstructed. Certificate eligibility is recalculated from lessons and best score. The certificate name is never saved. See the [release notes](CHANGELOG.md).

## Project Roadmap

Select **Projects** or open `#roadmap`. Each card includes a diagram, a prediction slider, expandable steps with expected observations, troubleshooting, a challenge and four evidence-based checks. Prerequisites are suggestions. Jump directly to any level to revise a technique.

| Level | Build or test | Free route |
| --- | --- | --- |
| 1 · `#project1` | Relate servo angle to pulse width and check power wiring | Wokwi Uno and virtual servo |
| 2 · `#project2` | Read a potentiometer and command two independent joints | Wokwi Uno and the 2R lab |
| 3 · `#project3` | Predict a tip position and compare the transform | FK lab, optional Python |
| 4 · `#project4` | Solve both elbow branches and test joint limits | IK lab, optional Python |
| 5 · `#project5` | Compare cubic motion, tracking error and gravity balance | Python and Dynamics lab |
| 6 · `#project6` | Convert a synthetic marker centroid into a metric target | Python, NumPy and OpenCV |
| 7 · `#project7` | Observe a topic and display a Xacro arm | ROS 2 Jazzy and RViz |
| 8 · `#project8` | Command that arm and measure its final position | Gazebo Harmonic and ros2_control |
| 9 · `#project9` | Pass a detected pose to a simulated pick-and-place task | MoveIt 2, Task Constructor and RViz |

The app runs the prediction exercises and the original 2R simulator. The guides explain how to run the external projects separately. Wokwi's public personal tier works for the first two levels. Physical components are optional. For ROS use Ubuntu 24.04 and Jazzy. The capstone uses a simulated Panda with a gripper and a synthetic image. Its planning scene models attachment without contact forces. No browser code connects to a motor, camera or ROS network.

Each checkbox saves immediately under `manipulator-lab.v1.projects.v1`. The roadmap suggests the first partially finished project, then the first untouched one. Uncheck an item to revisit it. Course reset leaves these records alone. Clearing site data removes both course and project data. A local preview and GitHub Pages have independent storage. **The fundamentals certificate still requires only the 32 lessons and a passing final assessment.**

![All nine project cards and local checklist progress](docs/roadmap.png)

## Completing the course

1. Open **[Progress](https://sahilvuppala.github.io/manipulator-lab/#completion)** to see your lesson count and follow links to unfinished lessons. Answer each lesson check correctly to earn its check mark.
2. Take the **[final assessment](https://sahilvuppala.github.io/manipulator-lab/#assessment)** at any time. Ten conceptual and ten numerical questions cover fundamentals, links, joints, architectures, FK, IK, standard DH, Jacobians, singularities and dynamics. Each question is worth five points. Pass with at least 16 of 20 correct (80%). Return to unfinished answers, review explanations after submitting and retake without penalty. Only the best score counts. The assessment does not mark lessons complete.
3. Once you have **32 of 32 lessons and a passing score**, open the **[certificate](https://sahilvuppala.github.io/manipulator-lab/#certificate)**. Enter your name, preview it and choose **Download PDF** or **Print**. The date is the first day both requirements were met, according to your device. A higher score updates the certificate without changing that date.

Manipulator Lab independently issues this non-accredited certificate based on browser-local completion data. There is no university endorsement, proctoring or external verification. The name is used only for rendering in the current view. The app never stores it or sends it to a server. No email is requested. The browser draws the certificate with local fonts and embeds it as an image in a one-page A4 landscape PDF. Check the preview for font support before saving.

![The 2R arm, joint controls and live results](docs/lab.png)

## A five-minute experiment

1. Open **Forward kinematics**. Set the two lengths to 1 m and the angles to 0° and 90°. The tool lands at (1, 1) m. Inspect the last column of the cumulative matrix in **Transforms**.
2. Open **Inverse kinematics** and switch elbows. Both solutions reach the same position. Compare the orientation. Drag the green target beyond the arm's reach to see the warning.
3. In **Jacobian**, set the elbow angle to 0°. The position Jacobian loses rank. The two column arrows become parallel.
4. In **Dynamics**, choose **Apply τ**, then **Balance gravity at rest**. Press play. Add payload without rebalancing and step again. Inspect the time histories in **Motion plots** and the signed bars in **Torque terms**.

## Controls

| Input | Orbit | Pan | Zoom | Reset view |
| --- | --- | --- | --- | --- |
| Mouse | Drag | Shift-drag or right-drag | Scroll | Fit button |
| Touch | One finger | Slide two fingers | Pinch or use + / − | Fit button |
| Keyboard with canvas focused | Arrow keys | Shift + arrows | + / − | Home |

In inverse kinematics, choose **Front** for a straight-on XY view. Drag the green crosshair, Alt-drag anywhere in the viewport or enter X and Y directly. If the point is outside the workspace, compare its radius with the displayed reach interval. Joint limits can still exclude either solution inside that interval.

Use **Menu** on small screens to change modes or lessons. Tab through controls, use arrow keys on sliders and press Enter to commit a number or check an exercise. Escape closes expanded views, menus and dialogs. Reduced motion disables button transitions. Simulation playback starts only on request.

The textbook has experiments, mathematical explanations, worked examples and instant-feedback checks. Revision includes comparison tables, definitions, formula sheets, 32 viva questions, 12 numerical exercises and bookmarks. The existing `manipulator-lab.v1.done` and `manipulator-lab.v1.saved` keys hold lesson and bookmark bits. A separate `manipulator-lab.v1.final.v1` key holds the current attempt, submission state, score history, best score and completion date. The `manipulator-lab.v1.last` key stores the last lesson or project. Records stay in this browser profile on this origin. **Revision → Reset progress** clears course progress, bookmarks, assessments and the last lesson location. It locks the certificate again and preserves project checks and project locations. Clearing site data also removes progress. Restricted storage can prevent persistence.

![A closed-chain Delta illustration in the textbook](docs/delta.png)

## Mathematical conventions and boundaries

- The 2R arm moves in a vertical XY plane. +Y is up, +Z points toward the front camera, and positive angles turn counterclockwise. Gravity is (0, −g). Both joint angles are relative, measured from +X at the base and from link one at the elbow.
- Calculations use f64 in SI units and radians. Controls display angles in degrees. The tool orientation is the unwrapped sum of the two joint angles. Rotation matrices use column vectors and standard DH. The spatial DH explorer is separate from the planar simulation.
- The position Jacobian is 2 × 2. The elbow-up branch uses negative elbow angle, with the target along +X as reference. The elbow-down branch uses the opposite sign. At a boundary the solutions can coincide modulo 2π. Equal link lengths at the origin admit arbitrary allowed shoulder angles with a fully folded elbow. Limits are bounded by ±180°. Infeasible targets leave the last valid pose visible. Workspace shading is a sampled mesh of the allowed joint rectangle. The solver uses analytic geometry.
- Central inertias are measured about Z through each link's centre of mass. The defaults represent slender uniform rods. Changing length preserves the fractional CoM location. Mass and inertia remain independently specified. Payload is a point mass at the tool. Yellow markers and arrows indicate CoMs and link weights.
- Required torque uses specified initial rates and constant accelerations. Applied torque uses fixed-step fourth-order Runge–Kutta at 480 Hz. One UI step advances eight substeps. Rewind restores the initial motion. Changing an input starts a fresh history. Forward and inverse kinematic playback illustrate a sinusoidal sweep. The Jacobian mode integrates your specified constant joint rates. Plots keep the most recent 720 display samples. Long frame delays are capped to avoid catch-up jumps.
- Hard stops pause at the last valid state. No impact response, friction, contact, collision checking, motor model or hardware control is included. Applied-torque runs stop if a joint speed exceeds 100 rad/s. Large torques and very small inertias can be numerically demanding. This is a teaching tool.
- Joint and architecture illustrations are conceptual. Their sliders represent joint coordinates or the Delta platform position inside a restricted working region. Only the 2R lab integrates dynamics.

![Angles, rates, accelerations, torques and their contributions](docs/plots.png)

## Build and test

Use stable Rust with a native linker. Install the WASM target and the CLI version matching the locked Rust crate.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.106 --locked
cargo test --locked
bash build.sh
```

On Windows, use `./build.ps1` in PowerShell in place of the final command. A matching [official prebuilt wasm-bindgen release](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.106) on PATH also works. The scripts compile the optimized build, generate browser bindings and copy the loader and icon to `dist/`.

Serve that directory using a static file server, for example `python -m http.server 8080 --directory dist --bind 127.0.0.1`. Open [localhost](http://127.0.0.1:8080/). Use HTTP with the `application/wasm` MIME type. Opening a local file directly can block module imports. The deployed app only needs a modern browser with WebAssembly and WebGL 2. If graphics are unavailable, the reading material and numerical tools still work.

[Validation notes and browser checks](docs/validation.md) describe reproducible checks. Tests cover analytical FK, both IK branches, workspace boundaries, folded configurations, joint limits, finite-difference Jacobians, DH composition, two independent dynamics formulations, gravity balance, energy drift and geometry.

## Source guide

| Path | Responsibility |
| --- | --- |
| `src/robot.rs` | Reusable kinematics, DH, dynamics, Newton–Euler cross-check and RK4 |
| `src/lab.rs` | Experiment state, mode transitions, samples and playback |
| `src/scene.rs`, `src/demos.rs` | Procedural meshes, transforms, camera and conceptual mechanisms |
| `src/render.rs` | WebGL 2 adapter, vertex and fragment shaders |
| `src/lessons.rs` | Lesson definitions, checks, revision, exercises and references |
| `src/assessment.rs`, `src/course.rs` | Final questions, scoring, local record format, eligibility and progress views |
| `src/roadmap.rs`, `src/roadmap/` | Project content, SVG diagrams, predictions and independent checklist state |
| `src/certificate.rs` | Canvas artwork, print preview source and local PDF download |
| `src/ui.rs`, `src/icons.rs`, `src/style.css` | Rust-generated controls, tables, plots and static styling |
| `src/browser.rs` | Rust event handling, routing, storage, animation timing and picking |
| `index.html` | Minimal module bootstrap and loading error state |
| `tests/analytical.rs` | Independent numerical and analytical assertions |
| `tests/roadmap.cjs` | Development-only browser checks for project navigation, progress and mobile layouts |
| `src/progress.rs`, `src/browser/transfer.rs` | Backup validation, file handling and local replacement |
| `tests/continuity.cjs` | Chrome restarts, resume, backup round trips, invalid imports and storage failures |
| `tests/completion.cjs` | Development-only Chrome regression checks for the course and PDF |

The app uses [glam](https://docs.rs/glam/0.30.9/glam/) for vector and matrix operations and [web-sys](https://docs.rs/web-sys/latest/web_sys/struct.WebGl2RenderingContext.html) for browser access. Rust creates the UI and generates the 3D geometry, SVG plots and icons. The GPU executes the embedded shaders. Browser JavaScript consists of the module loader and generated wasm-bindgen bindings. No JavaScript application framework, remote font, tracker, database or paid service is needed.

## Deployment

The [managed GitHub Pages workflow](https://github.com/sahilvuppala/manipulator-lab/actions) publishes the root of `gh-pages` whenever a new static release is pushed. Only the four files from `dist/` belong on that branch. Relative asset paths and hash-based navigation keep the site under the repository subpath. When changing the WASM build, update both asset version queries in `index.html` together so returning browsers load matching bindings and binary.

Run `./scripts/release.ps1` to test and build without publishing. From a clean checkout with a configured Git identity, an existing `gh-pages` branch and push access to origin, `./scripts/release.ps1 -Publish` also updates that branch. The script uses a separate Git index and a fast-forward push.

The [source-build workflow template](ci/pages.yml) is provided for installations that want to rebuild on every push to `main`. Activating it requires workflow write access. Place it at `.github/workflows/pages.yml` and select GitHub Actions as the [Pages publishing source](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages). It runs the Rust tests, verifies the wasm-bindgen archive checksum, builds the optimized WASM bundle and publishes the static site. The current release uses the managed branch workflow.

This public project uses [standard GitHub-hosted runners](https://docs.github.com/en/billing/concepts/product-billing/github-actions) and fits within [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits).

## Reading and attribution

The explanations, examples, diagrams, models and exercises were written for this project. These sources provide background and conventions.

- Kevin M. Lynch and Frank C. Park, [Modern Robotics](https://modernrobotics.northwestern.edu/nu-gm-book-resource/), chapters 2–6 and 8, on configuration spaces, rigid motions, kinematics and dynamics.
- Harry Asada, [Introduction to Robotics](https://ocw.mit.edu/courses/2-12-introduction-to-robotics-fall-2005/pages/lecture-notes/), MIT OpenCourseWare, on manipulator design, differential kinematics and force analysis.
- Russ Tedrake, [Underactuated Robotics, Chapter 3](https://underactuated.mit.edu/acrobot.html), for two-link mechanics. The angle origin and actuation differ from this lab.
- VEX Education, [Robot Configurations](https://education.vex.com/stemlabs/workcellv1/stemlab/manual-movements/robot-configurations), for industrial examples.
- J. Denavit and R. S. Hartenberg, [A Kinematic Notation for Lower-Pair Mechanisms Based on Matrices](https://doi.org/10.1115/1.4011045), 1955, for the frame convention.

## Roadmap and license

V2 is reserved for 3-DOF and 5-DOF simulators, V2.1 for the Figma redesign and V2.2 for performance, stability and foldable optimization. These changes remain outside V1.4.

[MIT License](LICENSE). Dependencies retain their respective licenses.
