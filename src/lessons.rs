//! Original course text, arranged by module. Entries are also the revision index.
use crate::{demos, lab::*, ui::*};
use std::fmt::Write;
pub struct Lesson {
    pub title: &'static str,
    concept: &'static str,
    experiment: &'static str,
    pub math_title: &'static str,
    pub math: &'static str,
    example: &'static str,
    question: &'static str,
    choices: [&'static str; 3],
    pub correct: usize,
    pub why: &'static str,
}
macro_rules! lesson {
    ($title:expr,$concept:expr,$try:expr,$name:expr,$math:expr,$example:expr,$question:expr,$options:expr,$correct:expr,$why:expr) => {
        Lesson {
            title: $title,
            concept: $concept,
            experiment: $try,
            math_title: $name,
            math: $math,
            example: $example,
            question: $question,
            choices: $options,
            correct: $correct,
            why: $why,
        }
    };
}
pub fn module(i: usize) -> Option<&'static str> {
    match i {
        0 => Some("01 · Fundamentals"),
        14 => Some("02 · Kinematics"),
        23 => Some("03 · Dynamics"),
        _ => None,
    }
}
pub const REVIEWS: [&str; 7] = [
    "Quick definitions",
    "Compare types",
    "Formula sheets",
    "Worked examples",
    "Viva practice",
    "Bookmarks",
    "Numerical practice",
];
pub static LESSONS:&[Lesson]=&[
lesson!("Links, joints & DOF","A manipulator moves a tool by connecting rigid links at joints. A joint lets neighbouring links move relative to one another. Each independent coordinate needed to specify the mechanism adds one degree of freedom (DOF). A configuration is one complete set of those coordinates. Configuration space contains all permitted sets. Workspace contains the tool locations those sets can produce.","Move only the shoulder. Watch both links turn. Then move only the elbow and find two different bends with similar tip positions.","Two spaces, one map","q = [θ₁, θ₂]ᵀ ∈ configuration space\np = f(q) = [x, y]ᵀ ∈ workspace","A free planar tool needs x, y and orientation. Two revolute joints give only two independent numbers. You can often choose x and y but the resulting orientation is constrained.","Adding a rigid extension to the second link adds how many DOF?",["One","Zero","Two"],1,"The extension changes reach. Only a new independent motion can add a DOF."),
lesson!("Revolute joint","A revolute pair (R) turns about a fixed axis. Bearings constrain the other motions. Motors and reducers make this the usual choice for a robot shoulder or wrist. A point off the axis follows a circular arc.","Turn the hinge and follow the arc of the orange block.","1 DOF · rotation","p = [r cos θ, r sin θ]ᵀ relative to the pivot\nArc length s = r |Δθ|, with angles in radians.","At radius 0.4 m a quarter turn sweeps 0.4 × π/2 = 0.628 m.","Which quantity stays fixed?",["Distance to the axis","World x","Orientation"],0,"Rigid rotation preserves radius while changing direction."),
lesson!("Prismatic joint","A prismatic pair (P) slides along one direction without turning. Linear guides on gantries and slides constrain rotation. Stroke and rail length bound travel.","Move the carriage up and down. The moving link stays parallel to itself.","1 DOF · translation","p = p₀ + d ê, where ê is a unit vector along the guide.","A vertical slide extends from 0.12 to 0.45 m. Its tool gains 0.33 m of height.","Which actuator imitates this joint when guided?",["Rotary table","Ball joint","Linear cylinder"],2,"A guided piston contributes one translation."),
lesson!("Cylindrical joint","A cylindrical pair permits rotation about a shaft and independent translation along it. A sliding sleeve can turn while changing height. Machines often realize this with separate R and P drives.","Change rotation, then change only slide. Check that neither control forces the other.","2 DOF · coaxial R and P","T = Rᵧ(θ) Tᵧ(d) = Tᵧ(d) Rᵧ(θ)","A 90° turn and 0.30 m rise give the same pose in either order because the translation follows the rotation axis.","How many independent commands?",["One","Two","Three"],1,"Rotation and travel are independent in a cylindrical pair."),
lesson!("Spherical joint","Three independent rotations share a centre. A ball joint can orient a link without translating its pivot. Industrial wrists approximate this with three intersecting revolute axes. Angle coordinates can become redundant at particular orientations.","Alter roll last. Watch the orange block turn around the link while its centre stays put.","3 DOF · orientation","R = Rᵧ(yaw) R𝓏(pitch) Rₓ(roll)\nRᵀR = I and det R = 1","Rolling a 0.85 m shaft by 90° changes a keyway direction, but the axial endpoint displacement is 0 m.","Which motion is excluded at the centre?",["Yaw","Roll","Translation"],2,"All three axes pass through the same fixed point."),
lesson!("Universal joint","Two intersecting hinge axes let a shaft tilt in two directions. A Cardan coupling transmits motion across misaligned shafts. The two hinges alone cannot supply independent roll.","Change both angles and inspect the cross at the pivot from above.","2 DOF · crossed hinges","R = Rᵧ(α) R𝓏(β)","For a 0.6 m shaft elevated 30°, height above the pivot is 0.6 sin 30° = 0.3 m regardless of yaw.","What separates this model from a spherical joint?",["One fewer rotation","One extra slide","No fixed pivot"],0,"There are only two independent hinge coordinates."),
lesson!("Helical joint","A screw constrains rotation and translation to occur together. A lead screw converts motor rotation to accurate feed in a positioning stage. Lead means axial travel per complete turn.","Turn the screw through one revolution. This model exaggerates the lead so the motion is easy to see.","1 DOF · screw constraint","d = h θ / (2π) = h N, where h is lead in m/rev and N is turns.","With a 5 mm lead and 2.5 turns the nut advances 12.5 mm. The illustration uses 0.16 m/rev.","Why is this a one-coordinate joint?",["It only slides","The lead fixes their ratio","It only turns"],1,"Specifying the turns determines the translation."),
lesson!("Planar joint","A planar pair slides in two directions and rotates about the surface normal. A fixture on a flat alignment table approximates it. Lift and tilt are constrained.","Move the plate in X and Z. Rotate the plate and compare its centre with the green edge point.","3 DOF · two translations and yaw","q = [x, z, ψ]ᵀ, with fixed height","Sliding 0.3 m in X and 0.4 m in Z moves the centre √(0.3² + 0.4²) = 0.5 m. A subsequent yaw about the centre adds no centre displacement.","Which motion would break contact?",["Sliding in X","Yaw","Lifting in Y"],2,"The normal displacement is constrained."),
lesson!("Cartesian robot","Three orthogonal prismatic axes (PPP) position a tool in a rectangular or Euclidean box. Straight rails simplify calibration and make gantries stiff. The supporting frame occupies the whole span. Typical uses include CNC loading and 3D printing.","Move the three slides separately. Each follows a fixed world direction.","Rectangular workspace · PPP","p = [x, y, z]ᵀ, V = Δx Δy Δz","Strokes 1.6, 1.1 and 1.0 m give an ideal volume of 1.76 m³. Fixtures reduce usable space.","What shape follows from independent bounded slides?",["Box","Sphere","Ring"],0,"Each coordinate has its own interval."),
lesson!("Cylindrical robot","A rotating column, lift and radial slide (RPP) sweep a cylindrical shell. The central clearance helps machine tending around a pedestal, but leaves a blind core. Long extensions can flex.","Change reach before turning the column. The tip sweeps a larger circle.","Cylindrical shell · RPP","x = r cos ψ, z = −r sin ψ, y = h\nV = π (rₘₐₓ² − rₘᵢₙ²) Δh for a full turn.","Radii 0.35 to 1.05 m and lift 0.95 m give π × 0.98 × 0.95 ≈ 2.92 m³.","What creates a central hole?",["High lift","Positive minimum radius","A full turn"],1,"A nonzero radial offset excludes the centre."),
lesson!("Spherical robot","A polar robot turns in azimuth, tilts in elevation and telescopes (RRP). Its shell sector reaches over obstacles into casting or handling stations. Restricted tilt and a minimum extension leave inaccessible regions.","Hold extension fixed and move the two angles. The tip stays on a sphere about the pivot.","Spherical sector · RRP","ρ = r cos β, y − y₀ = r sin β\nx = ρ cos ψ, z = −ρ sin ψ","At 1 m extension and 30° elevation the horizontal radius is 0.866 m and the rise is 0.500 m.","Which drive changes distance to the pivot?",["Yaw","Elevation","Extension"],2,"Angles change direction. The prismatic stage changes radius."),
lesson!("Articulated robot","A serial chain of rotary joints folds around obstacles. Three positioning axes (RRR) sweep a rounded volume with inner exclusions. Additional wrist axes can orient welding or painting tools. Flexibility comes with multiple IK branches and singularities.","Bend the elbow, then turn the base. Observe the circular sweep of a bent chain.","Yaw plus a planar 2R arm","ρ = L₁ cos θ₁ + L₂ cos(θ₁ + θ₂)\ny − y₀ = L₁ sin θ₁ + L₂ sin(θ₁ + θ₂)","With 0.72 and 0.60 m links the largest shoulder-to-tip distance is 1.32 m, achieved when aligned.","Which elbow gives maximum reach?",["Straight","Right angle","Fully folded"],0,"Collinear outward links add their full lengths."),
lesson!("SCARA","Two parallel revolute axes drive a horizontal arm. A vertical slide inserts parts and an optional tool spin sets yaw. Selective compliance helps assembly and fast placement. The annular work region and limited tilt constrain access.","Change the two horizontal angles. Now use only the insertion slide.","Annular prism · RRP positioning","|L₁ − L₂| ≤ ρ ≤ L₁ + L₂, y = y₀ − d","For 0.60 and 0.52 m links the ideal radial interval is 0.08 to 1.12 m. Joint limits narrow it.","Which axis performs insertion here?",["Shoulder","Vertical slide","Elbow"],1,"Both rotary axes preserve the tool height."),
lesson!("Parallel / Delta","Three chains share a fixed overhead base and one light moving platform. Paired rods constrain orientation. The small moving mass supports fast sorting and packaging. Intersecting reach constraints produce a bounded, dome-like region and limit payload and access.","Move the platform within a small central box. Each elbow must adapt, even when the platform moves along one axis.","Closed chains · 3 translations","For each leg i, ‖elbowᵢ − platform jointᵢ‖ = rod length. The platform must satisfy all three constraints.","A 1.12 m rod with 0.40 m horizontal separation needs √(1.12² − 0.40²) ≈ 1.046 m vertical separation.","How many chains must reach the same pose?",["Any one","Any two","All three"],2,"Each closed loop must satisfy its own rod constraint."),

lesson!("Coordinate frames","A frame attaches an origin and three orthogonal unit directions to a body. The same tool has different coordinates in the base and elbow frames. A translation changes the origin. Components must be expressed in the same frame before adding them.","Set both angles to zero. Change d₁ and watch the origin move along blue Z. Red is X and green is Y.","Translation and basis","ᵃp = ᵃoᵦ + ᵃRᵦ ᵇp. The columns of R are the local axes expressed in the parent.","A point 0.4 m along local X from a parallel frame at (1, 2, 0) is at (1.4, 2, 0) in world coordinates.","Which object changes under pure translation?",["Basis directions","Origin","Axis lengths"],1,"Translation shifts all points equally, leaving differences unchanged."),
lesson!("Rotation matrices","A rotation maps local basis columns into parent coordinates while preserving lengths and handedness. Positive angles use the right hand about the axis. For Z rotation the local X axis becomes (cos θ, sin θ, 0) and the Y axis is perpendicular.","Set θ₁ to 90° and α₁ to zero. Compare red X of frame 1 with green Y of frame 0.","Rotation about Z","R𝓏(θ) = [[cos θ, −sin θ, 0], [sin θ, cos θ, 0], [0, 0, 1]]\nR⁻¹ = Rᵀ because the columns are orthonormal.","At +90°, local (2, 0, 0) becomes (0, 2, 0). A second +90° gives (−2, 0, 0).","What is the first column for a positive quarter turn?",["(0, 1, 0)","(1, 0, 0)","(0, −1, 0)"],0,"The first column is the rotated local X axis."),
lesson!("Homogeneous transforms","A 4 × 4 matrix packages rotation and translation. Append 1 to a point and 0 to a direction, so translation affects only the point. When frames form a chain, adjacent frame indices cancel in the matrix product.","Change the elbow and compare A₁ with A₁ A₂. Then change α₁ to tilt the entire downstream frame.","Composition","T = [ R  p ] with last row [0 0 0 1]\n⁰T₂ = ⁰T₁ ¹T₂, p₀₂ = p₀₁ + R₀₁ p₁₂","If frame 1 is at (1, 0, 0) and turned 90° about Z, a local shift (1, 0, 0) ends at (1, 1, 0).","What homogeneous weight represents a direction?",["−1","1","0"],2,"Multiplying the translation column by zero removes its influence."),
lesson!("DH convention","Standard Denavit–Hartenberg parameters describe one joint-to-link transform. Align zᵢ₋₁ with joint i. Choose xᵢ along the common normal to successive Z axes. Measure θ and d about and along the old Z, then a and α along and about the new X. In the planar 2R model d and α vanish. This explorer also permits spatial offsets and twists.","Increase d₁ and α₁ independently. Look at the last column and the new blue Z axis in frame 1.","Standard DH order","Aᵢ = R𝓏(θᵢ) T𝓏(dᵢ) Tₓ(aᵢ) Rₓ(αᵢ)\nTranslation column = [aᵢ cos θᵢ, aᵢ sin θᵢ, dᵢ]ᵀ","At θ = 90°, d = 0.2 m, a = 0.5 m and α = 0°, the origin is (0, 0.5, 0.2) m.","Which parameter is normally variable for a prismatic joint?",["a","d","α"],1,"Standard DH places prismatic displacement along the previous Z axis."),
lesson!("Forward kinematics","Forward kinematics maps a known configuration to a tool pose. The elbow angle is measured relative to the first link. Both link projections therefore use the shoulder angle. Add horizontal components for x and vertical components for y.","Set both lengths to 1 m. Try 0° and 90° and verify the tip using the transform tab.","Project and add","φ = θ₁ + θ₂\nx = L₁ cos θ₁ + L₂ cos φ\ny = L₁ sin θ₁ + L₂ sin φ","At θ₁ = 30°, θ₂ = 60° and L₁ = L₂ = 1 m, φ = 90°. Thus x = 0.866 + 0 = 0.866 m and y = 0.5 + 1 = 1.5 m.","For two 1 m links at (90°, −90°), what is the tip?",["(1, 1) m","(0, 2) m","(2, 0) m"],0,"The first link points up and the second to the right."),
lesson!("Inverse kinematics","Inverse kinematics asks which joints put the tool at a chosen point. Squaring and adding the FK coordinates cancels the global rotation. This leaves the cosine of the elbow angle. The sign of the sine selects a branch. Finally subtract the internal triangle angle from the target bearing.","Drag the green target or enter x and y. Switch elbows. Try x = 3 m and read the reach warning.","Solve the triangle","D = (x² + y² − L₁² − L₂²) / (2 L₁ L₂)\nθ₂ = atan2(±√(1 − D²), D)\nθ₁ = atan2(y,x) − atan2(L₂ sin θ₂, L₁ + L₂ cos θ₂)\n|D| > 1 excludes a real solution. Check joint limits afterwards.","With unit links and target (1, 1), D = 0. Elbow up gives (90°, −90°) and elbow down gives (0°, 90°). Both reach the same point with different orientations.","Which D rules out both branches?",["0.4","−1","1.2"],2,"A real cosine lies between −1 and 1."),
lesson!("Jacobian","The position Jacobian collects the two partial derivatives of tip position. Its columns are velocities per unit joint rate. Differentiating cos θ gives −sin θ when θ is measured in radians. The full planar pose Jacobian adds the row [1, 1] for orientation.","Set one joint rate to 1 rad/s and the other to 0. Compare tip velocity with the corresponding column. Blue and orange show the columns at 0.24 scale. Green shows velocity at 0.18 scale.","Velocity map","ṗ = J(q) q̇, φ = θ₁ + θ₂\nJ = [[−y, −L₂ sin φ], [x, L₂ cos φ]]\ndet J = L₁ L₂ sin θ₂","For unit links at (0°, 90°), J = [[−1, −1], [1, 0]]. Rates (2, −1) rad/s give ṗ = (−1, 2) m/s.","What does the first column measure?",["Gravity","Tip velocity for q̇ = (1, 0)","Joint acceleration"],1,"Matrix multiplication by the first basis vector selects the first column."),
lesson!("Reachable workspace","The tool distance from the shoulder lies between the folded and extended radii. With unrestricted rotation the tool sweeps an annulus. Joint limits cut away sectors and can produce an asymmetric boundary. Blue shading samples the permitted angle pairs.","Narrow the shoulder limits, then change the link lengths. Compare the shading with the unrestricted radial bound.","Triangle inequality","|L₁ − L₂| ≤ √(x² + y²) ≤ L₁ + L₂\nFull annulus area = 4π L₁ L₂","For 1.2 m and 1 m links, radii span 0.2 to 2.2 m. A point 0.1 m from the shoulder is too close.","When does the inner hole close for unrestricted joints?",["Equal lengths","Longer first link","Longer second link"],0,"The folded radius is the absolute difference of lengths."),
lesson!("Singularities","At a singular configuration the position Jacobian loses rank. When both links align, their instantaneous velocities are parallel. No finite joint speeds can produce a nonzero radial tip velocity at that instant. Just before alignment some requested velocities demand very large rates.","Approach θ₂ = 0°. Observe the determinant and the two column arrows. Repeat at 180°.","Loss of a velocity direction","det J = (−y)L₂ cos φ + x L₂ sin φ = L₁ L₂ sin θ₂\nRank drops from 2 to 1 at θ₂ = kπ.","With 1 m links at θ₂ = 1°, det J ≈ 0.01745 m². At 0° it is zero. With θ₁ also zero, both Jacobian columns point along Y.","At full extension along X, which velocity is impossible instantly?",["Upward","Downward","Outward along X"],2,"Both joints then generate only tangential motion."),
lesson!("Mass, CoM & inertia","Mass resists translation. The centre of mass (CoM) is the mass-weighted average position. The moment of inertia measures resistance to rotation around a chosen axis. The yellow markers show each CoM. Here Iᵢ is the central moment about a parallel Z axis, and rᵢ is measured from the preceding joint.","Slide the second CoM outward, then change the payload. Compare the shoulder and elbow holding torques.","Parallel-axis theorem","r = Σ mⱼ rⱼ / Σ mⱼ, I = ∫ ρ² dm\nI about pivot = I about CoM + m r². A slender uniform rod has I about CoM = mL²/12.","A 2 kg uniform rod, 1.2 m long, has I = 0.24 kg·m². Moving the axis to its end gives 0.24 + 2 × 0.6² = 0.96 kg·m².","Doubling radius multiplies a point mass contribution by what?",["2","4","8"],1,"The distance enters as a square."),
lesson!("Motion & acceleration","Kinematics describes motion. Dynamics explains the forces that cause it. Angular velocity is the rate of angle change and acceleration is the rate of velocity change. Even constant joint rates can accelerate the tool as its velocity direction turns.","Choose Required τ and vary the rates and accelerations. Press play and inspect Motion plots. Acceleration stays constant until a limit stops motion.","From angles to acceleration","q̇ = dq/dt, q̈ = dq̇/dt\nṗ = J q̇, p̈ = J q̈ + J̇ q̇","Starting at rest with constant 2 rad/s² for 0.5 s gives velocity 1 rad/s and angle change ½ × 2 × 0.5² = 0.25 rad.","Can a link rotating at constant speed have tip acceleration?",["Yes","Never","Only with gravity"],0,"Centripetal acceleration follows from the changing direction of velocity."),
lesson!("Force & torque","Force changes linear momentum. Torque is the turning effect of a force around an axis. A perpendicular lever arm gives the largest magnitude. The arrows represent weight forces, which point down in this model. An actuator must oppose them to hold still.","Set both angles to zero and increase payload by 1 kg. The extra shoulder torque depends on the full horizontal reach.","Moments and virtual work","F = ma, τ𝓏 = rₓ Fᵧ − rᵧ Fₓ\nFᵀ δp = Fᵀ J δq gives τ = Jᵀ F for an applied tip force.","A 10 N downward force 0.4 m to the right produces −4 N·m about Z. Holding it requires +4 N·m.","Which force at the tip produces zero moment about the shoulder?",["Tangential","Perpendicular to radius","Along the radius"],2,"A radial force has zero perpendicular lever arm."),
lesson!("Lagrangian method","Use energy to derive joint torques without solving for internal reactions. Sum translational and rotational kinetic energies of the links and payload. Height determines gravitational potential. Differentiate the Lagrangian with respect to the coordinates and their rates.","Change rates with zero acceleration. Watch kinetic energy and the velocity term respond. Then set gravity to zero.","Euler–Lagrange equation","K = ½ q̇ᵀ M(q) q̇, U = Σ mᵢ g yᵢ, ℒ = K − U\nτᵢ = d/dt (∂ℒ/∂q̇ᵢ) − ∂ℒ/∂qᵢ\nG = ∂U/∂q","For a point mass at radius r, K = ½mr²θ̇² and U = mgr sin θ. Differentiation gives τ = mr²θ̈ + mgr cos θ. With m = r = 1, θ = 0 and θ̈ = 2, τ = 11.81 N·m.","Which derivative produces the gravity compensation vector?",["∂K/∂q̇","∂U/∂q","∂U/∂q̇"],1,"Gravitational force does negative potential work. The compensating actuator term is the positive gradient."),
lesson!("Newton–Euler method","A forward pass propagates velocities and accelerations from the base. A backward pass adds the force and moment needed for each body, carrying the child reaction to its parent. This gives the same ideal torques as an energy derivation. Compare the live force recursion with the energy model below.","Set rates and accelerations to zero. Change the distal mass and observe how both motors share the load.","Planar force and moment balance","Fᵢ = mᵢ(aᶜᵢ − g⃗) + Fchild\nτᵢ = Iᵢ αᵢ + (rᶜᵢ × mᵢ(aᶜᵢ − g⃗))𝓏 + τchild + (rchild × Fchild)𝓏","A stationary horizontal pair of 1 m massless links holding 1 kg needs 9.81 N·m at the elbow. The shoulder supports that moment plus 1 × 9.81 = 19.62 N·m in total.","Where does the backward force pass begin?",["At the tool end","At the shoulder","At the base frame only"],0,"A parent must know the load transmitted by its child."),
lesson!("Inertia matrix","The symmetric mass matrix translates joint accelerations into inertial torque. Off-diagonal elements capture coupling. Accelerating the elbow may load the shoulder even when the shoulder acceleration is zero. The payload is a point mass at the tool.","Set gravity and both velocities to zero. Apply only elbow acceleration. Compare the two torques with column two of M.","Inertial torque","τᴹ = M q̈, k = L₁(m₂r₂ + mₚL₂), D = I₂ + m₂r₂² + mₚL₂²\nM₂₂ = D, M₁₂ = M₂₁ = D + k cos θ₂\nM₁₁ = I₁ + m₁r₁² + (m₂ + mₚ)L₁² + D + 2k cos θ₂","Two 1 kg, 1 m uniform rods straight out with no payload have M₂₂ = 1/12 + 1/4 = 1/3 kg·m² and M₁₂ = 5/6. With q̈ = (0, 3), inertial torque is (2.5, 1) N·m.","Which entry equals M₁₂?",["M₁₁","M₂₂","M₂₁"],2,"Kinetic energy gives a symmetric mass matrix."),
lesson!("Velocity coupling","Rotating links generate velocity-dependent inertial effects. The cross product of joint rates produces a Coriolis term. Squared speeds produce centrifugal terms. C itself depends on convention, but its product with q̇ is fixed by these equations.","Disable gravity and acceleration. Reverse one rate and then both. Compare the products and squares.","Coriolis and centrifugal terms","h = L₁(m₂r₂ + mₚL₂) sin θ₂\nC q̇ = [−h(2θ̇₁θ̇₂ + θ̇₂²), hθ̇₁²]ᵀ","At h = 0.5 kg·m² and rates (2, 3) rad/s the terms are −0.5(12 + 9) = −10.5 N·m and 0.5 × 4 = 2 N·m.","Reverse both rates. What happens to the velocity terms?",["Both reverse","Both stay the same","Both vanish"],1,"All terms contain products of two rates."),
lesson!("Gravity compensation","A stationary arm still needs torque to balance the moments from each mass. With +Y upward and angles from +X, a mass at horizontal coordinate x contributes mgx to the shoulder holding torque. Joint two supports only the distal loads.","Use Apply τ and Balance gravity at rest, then play. Rewind and change payload without updating the applied torque.","Holding torque","φ = θ₁ + θ₂, G₂ = g(m₂r₂ + mₚL₂) cos φ\nG₁ = g[m₁r₁ + (m₂ + mₚ)L₁] cos θ₁ + G₂","Two uniform 1 kg, 1 m horizontal rods with no payload require G₂ = 4.905 N·m and G₁ = 19.62 N·m. Both vanish when straight up.","What torque holds an ideal stationary arm?",["G(q)","M q","Zero in every pose"],0,"At rest the velocity and acceleration terms vanish."),
lesson!("Equations of motion","Inverse dynamics finds the actuator torques for specified motion. Forward dynamics finds acceleration from supplied torques and integrates it through time. This ideal rigid model excludes friction, contact, actuator saturation and impacts. Simulation pauses before a joint limit.","Compare Required τ with Apply τ. Use a small torque, open Motion plots and single-step. The model integrates with fixed 1/480 s RK4 steps under constant applied torque.","Two directions of one model","τ = M(q) q̈ + C(q,q̇) q̇ + G(q)\nq̈ = M⁻¹(τ − C q̇ − G)\nAngles use radians in the equations. Torques are in N·m.","For a joint with contributions 2.5, −0.8 and 9.1 N·m, the total is 10.8 N·m. Changing only the gravity term to zero leaves 1.7 N·m.","What is the first unknown in forward dynamics?",["Required torque","Payload","Acceleration"],2,"Known torque and state determine acceleration through the mass matrix."),
];
pub fn bookmark(i: usize, saved: u64) -> String {
    button(
        "bookmark",
        "save",
        if saved >> i & 1 == 1 {
            "Saved"
        } else {
            "Bookmark"
        },
        "outline",
    )
}
pub fn intro(i: usize, saved: u64, done: u64) -> String {
    let l = &LESSONS[i];
    let unit = if i < 14 {
        0
    } else if i < 23 {
        14
    } else {
        23
    };
    format!("<div class='intro'><div class='heading'><div><div class='eyebrow'>{} · Lesson {:02} {}</div><h1>{}</h1></div><div class='actions'><div id='bookmark'>{}</div>{}</div></div><p>{}</p><div class='try'><b>Try it</b>　{}</div></div>",module(unit).unwrap(),i+1,if done>>i&1==1{"✓"}else{""},l.title,bookmark(i,saved),button(&format!("lab{}",mode(i)),"cube","Open 2R lab","primary"),l.concept,l.experiment)
}
fn quiz(i: usize) -> String {
    let l = &LESSONS[i];
    let mut s = format!("<div class='quiz'><p>{}</p>", l.question);
    for (j, choice) in l.choices.iter().enumerate() {
        s += &button(&format!("ans{j}"), "", choice, "outline")
    }
    s += "<div role='status' id='feedback'></div></div>";
    s
}
pub fn lesson_end(i: usize, _: u64) -> String {
    let end = i + 1 == LESSONS.len();
    format!("<section class='card article'><h3>Worked example</h3><p>{}</p><h3>Check your understanding</h3>{}<div class='row'>{}{}</div></section>{}",LESSONS[i].example,quiz(i),button("review2","jac","Formula sheets","outline"),button(&if end{"review4".into()}else{format!("learn{}",i+1)},"arrow",if end{"Viva practice"}else{"Next lesson"},"primary"),sources())
}
pub fn live(i: usize, l: &Lab) -> String {
    let q = l.motion.q;
    let x = l.arm.fk(q);
    let a = l.arm;
    let t = a.terms(l.motion);
    match i{
 1..=13=>{
 let mut s="<div class='readouts'>".to_string();
 for(j,&axis)in demos::axes(i).iter().enumerate(){
 write!(s,"<div><span>{axis}</span><strong>{:.3} <small>{}</small></strong></div>",demos::physical(i,l)[j],demos::dimensions(i)[j].2).unwrap()}
 s+="</div>";
 if i==6{write!(s,"<p>Axial travel = 0.16 × turns = {:.3} m</p>",demos::physical(i,l)[0]*0.16).unwrap()}
 s
 }
 14..=17=>format!("{}<div class='matrices'>{}</div>",dh_table(l),l.matrices().into_iter().zip(["A₁","A₂","A₁ A₂"]).map(|(m,n)|matrix(n,m)).collect::<String>()),
 19=>format!("<p>Target ({:.3}, {:.3}) m · D = {:.4} · Current tip ({:.3}, {:.3}) m</p>",l.target.x,l.target.y,(l.target.length_squared()-a.l.length_squared())/(2.*a.l.x*a.l.y),x.x,x.y),
 20|22=>jac(l),
 21=>format!("<p>Unrestricted reach {:.2} to {:.2} m · Tip radius {:.3} m</p>",(a.l.x-a.l.y).abs(),a.l.x+a.l.y,x.length()),
 27=>{
 let d=l.sample().values;
 let (tau,force)=a.newton_euler(l.motion,d[2]);
 format!("<p>Elbow reaction = ({:.3}, {:.3}) N<br>Newton–Euler τ = ({:.3}, {:.3}) N·m<br>Difference from the energy model = {:.2e} N·m</p>{}",force.x,force.y,tau.x,tau.y,tau.distance(d[3]),terms(l))
 }
 23..=31=>{
 let d=l.sample().values;
 let kinetic=0.5*l.motion.v.dot(t.mass*l.motion.v);
 format!("<p>M = [[{:.3}, {:.3}], [{:.3}, {:.3}]] kg·m²<br>K = {kinetic:.3} J · U = {:.3} J · q̈ = ({:.3}, {:.3}) rad/s²</p>{}",t.mass.x_axis.x,t.mass.x_axis.y,t.mass.y_axis.x,t.mass.y_axis.y,a.energy(l.motion)-kinetic,d[2].x,d[2].y,terms(l))
 }
 _=>format!("<p>φ = {:.2}° + {:.2}° = {:.2}°<br>x = {:.3} + {:.3} = {:.3} m<br>y = {:.3} + {:.3} = {:.3} m</p>",q.x.to_degrees(),q.y.to_degrees(),(q.x+q.y).to_degrees(),a.l.x*q.x.cos(),a.l.y*(q.x+q.y).cos(),x.x,a.l.x*q.x.sin(),a.l.y*(q.x+q.y).sin(),x.y)
 }
}
fn sources() -> String {
    "<details class='article'><summary>Sources &amp; further reading</summary><p>Original text, models and exercises. For the underlying conventions, see Lynch and Park, <a href='https://modernrobotics.northwestern.edu/nu-gm-book-resource/' target='_blank' rel='noopener'>Modern Robotics</a> (Ch. 2–6, 8), Asada, <a href='https://ocw.mit.edu/courses/2-12-introduction-to-robotics-fall-2005/pages/lecture-notes/' target='_blank' rel='noopener'>Introduction to Robotics</a>, MIT OCW, and Tedrake, <a href='https://underactuated.mit.edu/acrobot.html' target='_blank' rel='noopener'>Underactuated Robotics</a>, Ch. 3 (different angle convention). Industrial examples draw on <a href='https://education.vex.com/stemlabs/workcellv1/stemlab/manual-movements/robot-configurations' target='_blank' rel='noopener'>VEX Robot Configurations</a>.</p></details>".into()
}
pub fn revision(i: usize, saved: u64, done: u64, question: usize) -> String {
    let mut s=format!("<div class='heading'><div><div class='eyebrow'>Revision · {} of {} mastered</div><h1>{}</h1></div>{}</div><section class='card article'>",done.count_ones(),LESSONS.len(),REVIEWS[i],button("clear","reset","Reset progress","outline"));
    if i == 6 {
        s+="<p>Enter your result in the units shown, rounded to two decimal places. Each problem links to the matching experiment.</p>";
        for (j, &(lesson, problem, unit, _, _)) in PRACTICE.iter().enumerate() {
            write!(s,"<h3>{:02} · {}</h3><p>{problem}</p><div class='exercise'><label><input id='answer{j}' type='number' step='any' aria-label='Answer {} in {unit}'> {unit}</label>{}{}</div><div id='response{j}' role='status'></div>",j+1,LESSONS[lesson].title,j+1,button(&format!("check{j}"),"check","Check","outline"),button(&format!("learn{lesson}"),"cube","Try in 3D","link")).unwrap()
        }
    } else if i == 4 {
        write!(
            s,
            "<h3>{:02} · {}</h3>{}<div class='row'>{}{}</div>",
            question + 1,
            LESSONS[question].title,
            quiz(question),
            button(
                &format!("learn{question}"),
                "book",
                "Review lesson",
                "outline"
            ),
            button("nextquiz", "arrow", "Next question", "primary")
        )
        .unwrap()
    } else if i == 1 {
        for (name, start, end) in [
            ("Joint comparison", 1, 8),
            ("Manipulator comparison", 8, 14),
        ] {
            write!(s,"<h3>{name}</h3><table><tr><th>Demo</th><th>Geometry / DOF</th><th>Motion and use</th></tr>").unwrap();
            for (j, l) in LESSONS.iter().enumerate().take(end).skip(start) {
                write!(
                    s,
                    "<tr><td data-label='Demo'>{}</td><td data-label='Geometry / DOF'>{}</td><td data-label='Motion and use'>{}</td></tr>",
                    button(&format!("learn{j}"), "", l.title, "link"),
                    l.math_title,
                    l.concept
                )
                .unwrap()
            }
            s += "</table>"
        }
    } else {
        if i == 5 && saved == 0 {
            s += "<p>Use Bookmark in any textbook lesson to keep it here.</p>";
            s += &button("learn0", "book", "Browse textbook", "outline")
        }
        if i == 2 {
            s+="<p>θ = q in radians · L is link length · r is CoM distance · mₚ is payload mass · +Y points up · g is the positive gravity magnitude.</p>"
        }
        for (j, l) in LESSONS.iter().enumerate() {
            if i == 5 && (saved >> j & 1) == 0 || i == 2 && j < 14 {
                continue;
            }
            write!(
                s,
                "<h3>{}</h3>",
                button(&format!("learn{j}"), "cube", l.title, "link")
            )
            .unwrap();
            match i {
                2 => write!(s, "<div class='equation'>{}</div>", l.math).unwrap(),
                3 => write!(s, "<p>{}</p>", l.example).unwrap(),
                0 => write!(
                    s,
                    "<p>{}.</p>",
                    l.concept.split(". ").next().unwrap().trim_end_matches('.')
                )
                .unwrap(),
                _ => write!(s, "<p>{}</p>", l.concept).unwrap(),
            }
        }
    }
    s += "</section>";
    s += &sources();
    s
}
pub fn guide() -> String {
    format!("<section class='dialog card'><div class='row'><h2 id='dialog-title'>Getting started</h2>{}</div><p>Open Projects to follow the optional nine-level Project Roadmap. Return to Textbook for course credit.</p><p>Move the blue shoulder and orange elbow sliders. Type a number for precision. The green point is the tool. Angles in the controls use degrees. Equations and rates use radians.</p><p>Drag the model to orbit, Shift-drag or right-drag to pan and scroll to zoom. Pinch to zoom or slide two fingers to pan. With the canvas focused, use arrows to orbit, Shift + arrows to pan, + or − to zoom and Home to reset. In inverse kinematics, drag the green crosshair or Alt-drag anywhere on the canvas.</p><p>Play traces a joint sweep in forward and inverse kinematics. The Jacobian lab uses your rates. Dynamics uses the selected torque or acceleration. One step advances 1/60 s. Rewind restores the starting state.</p><p>Answer a question correctly to complete a lesson. Open Progress to find unfinished lessons, take the final assessment and earn an independent certificate. Your progress and bookmarks stay in this browser.</p><div class='actions'>{}{}</div></section>",small("close","close","Close"),button("learn0","book","Open textbook","primary"),button("close","","Explore lab","outline"))
}
pub fn confirm_clear() -> String {
    format!("<section class='dialog card'><h2 id='dialog-title'>Clear local course data?</h2><p>This clears lessons, the last lesson location, bookmarks, final assessment answers, scores and certificate eligibility in this browser. Project checklists stay saved.</p><div class='actions'>{}{}</div></section>",button("close","","Cancel","outline"),button("confirmed","reset","Clear progress and bookmarks","primary"))
}
/// Lesson index, prompt, expected units, unrounded result, working.
pub const PRACTICE:&[(usize,&str,&str,f64,&str)]=&[
 (1,"A 0.75 m arm turns through 120°. How far does the tip travel along the arc?","m",std::f64::consts::FRAC_PI_2,"s = 0.75 × 120π/180"),
 (6,"A screw with a lead of 8 mm per turn makes 3.25 turns. Find the axial travel.","mm",26.,"d = 8 × 3.25"),
 (8,"Find the ideal workspace volume for strokes of 1.2, 0.8 and 0.5 m.","m³",0.48,"V = 1.2 × 0.8 × 0.5"),
 (17,"A DH row has θ = 60°, a = 1.2 m, d = 0.4 m and α = 30°. What is its X translation?","m",0.6,"x = a cos θ = 1.2 × 0.5"),
 (18,"At θ₁ = 30° and θ₂ = 60° with lengths 1.2 and 0.8 m, calculate tool height above the base origin.","m",1.4,"y = 1.2 sin 30° + 0.8 sin 90°"),
 (19,"Unit links reach (1, 1) m. What is the signed elbow angle for the elbow-up solution?","°",-90.,"D = 0, θ₂ = −acos(0)"),
 (20,"For L₁ = 1.5 m, L₂ = 0.8 m and θ₂ = −30°, calculate the position Jacobian determinant.","m²",-0.6,"det J = 1.5 × 0.8 × sin(−30°)"),
 (21,"The link lengths are 1.5 m and 0.9 m. What is the minimum radius with unrestricted revolute joints?","m",0.6,"r = |1.5 − 0.9|"),
 (23,"A 3 kg uniform slender rod is 1.2 m long. Find its central moment of inertia about a perpendicular axis.","kg·m²",0.36,"I = 3 × 1.2² / 12"),
 (25,"A downward force of 12 N acts at (0.35, 0.5) m. Calculate its signed moment about the origin.","N·m",-4.2,"τ = 0.35 × (−12) − 0.5 × 0"),
 (29,"If h = 0.4 kg·m² and joint rates are (2, −1) rad/s, calculate the first velocity term.","N·m",1.2,"−0.4 × (2 × 2 × (−1) + 1)"),
 (30,"A 1.5 kg payload is 1.8 m horizontally to the right of the base. With g = 9.81 m/s², what extra torque must the shoulder supply to hold it?","N·m",26.487,"ΔG₁ = 1.5 × 9.81 × 1.8")
];
