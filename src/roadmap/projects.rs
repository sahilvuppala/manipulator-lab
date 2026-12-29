use super::{step, Project};

pub const PROJECTS:[Project;9]=[
Project {
 short:"Servo control", title:"Arduino servo basics",
 goal:"Wire one servo safely and turn a pulse width into a repeatable joint angle.",
 needs:"Start here. You only need to recognise positive supply, ground and a signal pin. Use the virtual circuit first.",
 prior:&[],free:"Wokwi in a browser is free for personal use. Use a public project and leave out private information. Create an Uno project, add a servo and add Servo in the Library Manager. The slider below models a calibrated servo.",
 hardware:"Uno R3, USB cable, positional hobby servo, jumpers and a regulated external supply matched to the servo. Arduino IDE and Servo library are free.",
 why:"A positional servo compares a target with an internal shaft sensor. Pulse-width modulation (PWM) here encodes position in the high time of each pulse. A typical 50 Hz signal repeats every 20 ms. Changing the pulse width changes the target. Motor power comes through a separate wire.",
 equation:"T = 1/f = 20 ms at 50 Hz\nExample calibration only\npulse = 1000 + 1000 × θ/180 µs\nduty = 100 × pulse / 20000 %",
 experiment:("Command angle · degrees",70,110,90),
 steps:&[
 step("Separate signal and power","Switch off before wiring. Check the pinout by label. In Wokwi only, use virtual 5V and GND for servo power. Connect D9 to the control pin. On a bench use the rated external supply for servo + and −, join its negative to Uno GND, and power the Uno by USB. Keep the positive rails separate. Never draw motor power from an I/O pin or the Uno regulator.","","The signal has a common ground reference. Check supply voltage and capacity against the data sheet, allowing at least the stall current. A simulator cannot reveal supply sag."),
 step("Find centre with the horn removed","Use a positional model whose specified range includes 1000–2000 µs and centre is 1500 µs, or adapt these limits first. Secure the servo, remove loads and keep fingers clear. The library repeats the pulses in the background. For the first run, leave loop() empty. Add its contents after confirming centre.",
 r#"#include <Servo.h>
Servo joint;
void setup() {
  joint.attach(9, 1000, 2000);
  joint.write(90);
}
void loop() {
  // Add these moves after checking centre
  delay(1500);
  joint.write(70);
  delay(1500);
  joint.write(110);
}"#,"The first command is approximately 1500 µs. A virtual model with different calibration may show a different angle. Record the indicated centre."),
 step("Check repeatability","Enable the two extra moves after the centre test. Watch three cycles, then switch off before fitting a lightweight pointer. Keep the sweep area clear. Record whether the pointer returns to the same marks.","","Two distinct, repeatable positions separated by a pause. The requested 40° difference is nominal. A write command gives no measurement of actual shaft angle.")],
 fix:"Continuous spinning suggests a continuous-rotation servo, where pulses request speed. For silence check D9, ground and the library. For resets, heat or buzzing, disconnect power immediately and check load, current capacity and travel before retrying. Ordinary analogWrite uses a different waveform.",
 challenge:"Predict the high time at 108°. Verify it with the slider, then explain why halving the frame rate while keeping duty fixed changes the target.",
 checks:["Identify signal, supply and shared ground.","Check voltage, current and pulse limits.","Predict the 90° pulse and centre the shaft.","Record two repeatable positions."],
 lessons:&[0,1,25],links:&[("Arduino · Servo motor basics","https://docs.arduino.cc/learn/electronics/servo-motors/"),("Wokwi · New Uno project","https://wokwi.com/projects/new/arduino-uno"),("Wokwi · Servo pins","https://docs.wokwi.com/parts/wokwi-servo"),("Adafruit · Common ground","https://learn.adafruit.com/trinket-gemma-servo-control/wiring")]
},
Project {
 short:"Manual arm", title:"Potentiometer arm",
 goal:"Map a knob to one joint, then steer a shoulder and elbow independently.",
 needs:"Know how to centre a positional servo and check its supply. A potentiometer is a variable voltage divider.",prior:&[1],
 free:"Wokwi Uno (free personal tier), Servo library, two virtual potentiometers and two virtual servos. Use the 2R lab to see the combined pose.",
 hardware:"Level 1 setup, two 10 kΩ linear pots and a second matched servo. Size the external supply for both stall currents together.",
 why:"The wiper samples a fraction of the Uno reference voltage. The Uno R3’s 10-bit analog-to-digital converter (ADC) reports 0–1023. Restrict output to a tested interval so the ends of the knob cannot drive into a mechanical stop. This knob sets a request. It does not sense the arm.",
 equation:"fraction ≈ ADC / 1023\nθ = 70° + floor(40° × ADC / 1023)\n512 counts → 90°",
 experiment:("A0 reading · counts",0,1023,512),
 steps:&[
 step("Calibrate one channel","With power removed, connect the two outer pot pins to Uno 5V and GND and the wiper to A0. The pot uses the board reference, separate from motor power. Turn the knob slowly after powering up. Open Serial Monitor at 9600 baud.",
 r#"void setup() { Serial.begin(9600); }
void loop() {
  Serial.println(analogRead(A0));
  delay(100);
}"#,"Log low, centre and high readings near 0, 512 and 1023. If reversed, exchange the outer leads with power off."),
 step("Make one joint follow","Replace the measurement sketch. Use the verified servo wiring and calibration from level 1. Attach only the shoulder first. Integer map truncates the scaled fraction. Sampling every 20 ms avoids a tight loop.",
 r#"#include <Servo.h>
Servo shoulder, elbow;
int target(int pin) {
  int raw = analogRead(pin);
  return map(raw, 0, 1023, 70, 110);
}
void setup() {
  shoulder.attach(9, 1000, 2000);
  // elbow.attach(10, 1000, 2000);
}
void loop() {
  shoulder.write(target(A0));
  // elbow.write(target(A1));
  delay(20);
}"#,"The shoulder moves through a bounded arc. Compare the slider with three measured ADC values."),
 step("Add the elbow","Power down. Repeat the circuit using A1 and D10. Share ground and verify both travel ranges unloaded. Uncomment both elbow lines. Hold one knob steady while moving the other, then reverse. In the <a href='#lab0'>FK lab</a> try q = command − 90° for each centred joint, assuming positive rotation matches the lab.","","Each knob changes a single relative angle. The elbow link still moves through space when only the shoulder turns.")],
 fix:"Random full-scale jumps suggest a floating wiper. For small jitter, update the command only after it changes by two degrees. If your measured ADC limits are narrower, constrain readings to those limits before mapping. Arduino map does not clamp.",
 challenge:"Reverse just the elbow by exchanging the two output limits. Predict the pose for both knobs fully clockwise before testing in simulation.",
 checks:["Log three A0 counts.","Match the midpoint command to 90°.","Test each knob with the other fixed.","Explain why the elbow moves with the shoulder."],
 lessons:&[0,1,11,18],links:&[("Wokwi · Uno simulator","https://wokwi.com/projects/new/arduino-uno"),("Wokwi · Potentiometer","https://docs.wokwi.com/parts/wokwi-potentiometer"),("Arduino · analogRead","https://docs.arduino.cc/language-reference/en/functions/analog-io/analogRead/")]
},
Project {
 short:"Forward kinematics",title:"Forward kinematics",
 goal:"Predict a tool position from two measured angles and check it in the 2R lab.",
 needs:"Use sine and cosine to project a length onto two axes. Knowing how a relative elbow angle works helps.",prior:&[2],
 free:"Use the <a href='#lab0'>2-DOF simulator</a> here. Python 3 is optional for checking the arithmetic.",
 hardware:"A two-link model, ruler and protractor for a second comparison.",
 why:"Add the link vectors in one frame. The elbow angle is measured from link one, so the second link points at q₁ + q₂. Omitting that rotation can look correct when the shoulder is at zero. Positive rotation is counterclockwise from +X and +Y points up.",
 equation:"x = L₁ cos q₁ + L₂ cos(q₁ + q₂)\ny = L₁ sin q₁ + L₂ sin(q₁ + q₂)\nError = √((x − xₘ)² + (y − yₘ)²)",
 experiment:("Elbow angle · degrees, unit links, shoulder at 0°",-180,180,90),
 steps:&[
 step("Establish the zero pose","Open <a href='#lab0'>Forward kinematics</a>, pause playback and set both lengths to 1 m. Use Front view. Set both angles to zero. Measure link lengths between joint centres if using a model. Convert centimetres to metres.","","The tool lies at (2, 0) m. Change only the elbow to 90° and expect (1, 1) m."),
 step("Make a prediction away from zero","For shoulder 30° and elbow 60°, the second link points straight up. Python’s trigonometric functions expect radians. The two terms in each line represent the two links.",
 r#"from math import sin, cos, radians
a, b = map(radians, (30, 60))
L1 = L2 = 1.0
x = L1*cos(a) + L2*cos(a+b)
y = L1*sin(a) + L2*sin(a+b)
print(round(x, 3), round(y, 3))"#,"The elbow is at (0.866, 0.500) m. The tool is at (0.866, 1.500) m with orientation 90°."),
 step("Compare two independent readings","Enter the predicted pose in the lab. Read the tool position and the translation column of the cumulative transform. Subtract your prediction from the displayed values and compute the error norm. Repeat with a negative elbow.","","Agreement within 0.001 m for rounded lab values. On a bench, report the actual error and ruler resolution separately.")],
 fix:"A mirrored result usually means clockwise angles or a downward image axis. A fixed offset suggests measuring from the wrong base. If only the nonzero shoulder case fails, check the angle sum and degree conversion.",
 challenge:"With unit links, find a nonzero shoulder angle and elbow angle that put the tip on the positive X axis. Explain the cancellation in y.",
 checks:["Reproduce the straight pose.","Predict the 30° and 60° result.","Confirm position in the transform matrix.","Report errors for two bent poses."],
 lessons:&[14,15,16,18],links:&[("Illinois · Robot kinematics","https://motion.cs.illinois.edu/RoboticSystems/Kinematics.html"),("Modern Robotics · Space-frame FK","https://modernrobotics.northwestern.edu/nu-gm-book-resource/4-1-1-product-of-exponentials-formula-in-the-space-frame/")]
},
Project {
 short:"Inverse kinematics",title:"Inverse kinematics",
 goal:"Reach a target with two elbow configurations and identify impossible requests.",
 needs:"Read a point in XY, compute a radius and verify a candidate with forward kinematics.",prior:&[3],
 free:"Use <a href='#lab1'>Inverse kinematics</a> and optionally Python 3. Keep this experiment in simulation.",hardware:"",
 why:"A target fixes the third side of a triangle. The cosine rule determines the elbow’s magnitude. Reflecting the triangle gives the other branch. Reach is a geometric test before checking joint limits. The two branches need not have the same tool orientation.",
 equation:"r = √(x² + y²),  |L₁ − L₂| ≤ r ≤ L₁ + L₂\nD = (r² − L₁² − L₂²)/(2L₁L₂)\nq₂ = ±acos D\nq₁ = atan2(y,x) − atan2(L₂ sin q₂, L₁ + L₂ cos q₂)",
 experiment:("Target x · cm, y = 1 m, unit links",0,230,100),
 steps:&[
 step("Draw the reach boundary","Set both lengths to 1 m and both joint ranges to ±180° in the <a href='#lab1'>IK lab</a>. Enable the workspace. Predict whether (1, 1) and (2.1, 0) m fit inside the outer circle. Enter the nearer target.","","Its radius is √2 m and D = 0. The two links meet at a right angle."),
 step("Recover both angles","This unit-link example rejects impossible radii before acos. The second atan2 removes the angle between link one and the base-to-target ray. At the equal-link origin any shoulder with a folded elbow works.",
 r#"from math import hypot, atan2, acos, sin, cos, degrees
x, y = 1.0, 1.0
r = hypot(x, y)
if r > 2:
    print("Outside reach")
elif r == 0:
    print("Folded family")
else:
    for sign in (-1, 1):
        b = sign * acos((x*x + y*y - 2)/2)
        a = atan2(y,x) - atan2(sin(b),1+cos(b))
        print(round(degrees(a), 2), round(degrees(b), 2))"#,"Switch branches in the lab. (90°, −90°) and (0°, 90°) both return (1, 1) m by FK."),
 step("Distinguish reach from permission","Set the elbow upper limit to 30°. Select the positive elbow branch and inspect the warning. Restore the limit, then try (2.1, 0) m. Compare with (2, 0) m.","","The limit blocks one branch. The far point has no solution and the last valid pose remains. At full extension the branches merge at a singularity.")],
 fix:"An acos domain error can mean an impossible target. Check units and radius before clipping tiny floating-point overshoot. A sudden elbow flip can come from changing branch. Compare valid solutions with the last joint angles before choosing.",
 challenge:"Set lengths to 1.2 and 0.8 m. Test a point 0.2 m from the base and explain the hole in the workspace.",
 checks:["Classify two targets by radius.","List both angle pairs.","Verify both with FK.","Separate a joint-limit failure from a reach failure."],
 lessons:&[18,19,21,22],links:&[("Illinois · Analytical IK","https://motion.cs.illinois.edu/RoboticSystems/InverseKinematics.html"),("Modern Robotics · Inverse kinematics","https://modernrobotics.northwestern.edu/nu-gm-book-resource/inverse-kinematics-of-open-chains/")]
},
Project {
 short:"Motion control",title:"Smooth motion & feedback",
 goal:"Shape a joint move, limit its speed and correct tracking error with feedback.",
 needs:"Understand a position command, a measured angle and the difference between them.",prior:&[2,4],
 free:"Python 3 with no packages, plus the <a href='#lab3'>Dynamics lab</a> for comparing torque and gravity. This example models a single velocity-controlled joint.",hardware:"",
 why:"A sudden position step asks for an abrupt change. A cubic reference starts and ends at rest. Feedback corrects lag by turning position error into speed. Clamp speed and position separately. This simple model assumes velocity tracks instantly, with no sensor delay or inertia.",
 equation:"s = t/T, 0 ≤ s ≤ 1\nqᵣ = 70° + 40°(3s² − 2s³), T = 2 s\nv = clamp(Kₚ(qᵣ − q), −35, 35) °/s\nq_next = clamp(q + v Δt, 70°, 110°)",
 experiment:("Move completed · percent",0,100,50),
 steps:&[
 step("Check feasibility first","Move the slider through the start, midpoint and end. The derivative peaks at s = 0.5. Compare 1.5 times the travel divided by duration with the speed limit. Shorten T on paper to one second.","","Peak demand rises from 30°/s to 60°/s. The faster move must fall behind with a 35°/s cap."),
 step("Close the loop in Python","Run the model for two seconds of motion and one second of settling. Each sample uses the last simulated position as the measurement. Kp = 6 per second. The final clamps enforce the permitted interval.",
 r#"def clamp(x, lo, hi):
    return min(hi, max(lo, x))
q, dt, Kp = 70., 0.02, 6.
for k in range(151):
    s = min(k*dt/2, 1.)
    ref = 70 + 40*s*s*(3 - 2*s)
    v = clamp(Kp*(ref-q), -35, 35)
    if k % 25 == 0:
        print(k*dt, round(ref,2), round(q,2), round(v,2))
    q = clamp(q + v*dt, 70, 110)"#,"At 1 s the target is 90° and the joint trails it. At 3 s the error is under 0.1°. Plot the two position columns to see the lag."),
 step("Separate feedback from load compensation","Compare Kp = 2 and 6 using the same timestep. In <a href='#lab3'>Dynamics</a> reset, select Apply τ, balance gravity at rest and step. Increase payload without balancing again and step. Observe the plots.","","The lower gain trails more. A fixed balancing torque cannot adapt to new load. The lab illustrates this disturbance separately from the Python feedback loop.")],
 fix:"If increasing gain drives the joint away, check the sign of the error. In the unsaturated constant-target model the error multiplier is 1 − Kp Δt. Values with magnitude ≥ 1 fail to decay. Never transfer these simulated gains directly to hardware.",
 challenge:"Inject a −5° position disturbance at sample 75. Count the samples until error stays below 1°, then change the speed cap and repeat.",
 checks:["Calculate the midpoint speed.","Record lag at one second.","Check both position and velocity bounds.","Compare two gains and explain the result."],
 lessons:&[20,24,30,31],links:&[("Modern Robotics · Time scaling","https://modernrobotics.northwestern.edu/nu-gm-book-resource/9-1-and-9-2-point-to-point-trajectories-part-2-of-2/"),("Modern Robotics · Robot control","https://modernrobotics.northwestern.edu/chapters/chapter11/")]
},
Project {
 short:"Computer vision",title:"Tabletop vision",
 goal:"Detect a marker with OpenCV and convert its pixel centre into a robot target.",
 needs:"Know XY frames and the reach test. Use a fixed, aligned overhead view of a flat table.",prior:&[3,4],
 free:"Python 3, NumPy and OpenCV. In a fresh virtual environment run <code>python -m pip install numpy opencv-python</code>. Generate the image in memory.",
 hardware:"A webcam on a rigid mount, matte marker and ruler for calibration trials.",
 why:"Pixels count right and down from the top left. Our table frame points right and up from pixel (160,120). A 100 mm reference spans 50 pixels. This uniform scale works for the ideal aligned plane. Perspective needs calibration and a planar homography. A single dot supplies neither depth nor grasp orientation.",
 equation:"u = m₁₀/m₀₀, v = m₀₁/m₀₀\nscale = 0.100/50 = 0.002 m/px\nx = (u − 160) × scale\ny = (120 − v) × scale",
 experiment:("Horizontal pixel u · 320 px image",0,319,210),
 steps:&[
 step("Make a known test frame","Save the Python blocks in order in marker.py. The image array has 240 rows and 320 columns. The circle centre uses the opposite order, (column, row). Thresholding keeps bright pixels and removes the dark table.",
 r#"import cv2 as cv
import numpy as np
img = np.zeros((240, 320), np.uint8)
cv.circle(img, (210, 95), 12, 255, -1)
_, mask = cv.threshold(img, 127, 255, cv.THRESH_BINARY)"#,"A white disk centred 50 pixels right and 25 pixels above the origin. Save mask with cv.imwrite('mask.png', mask) to inspect it."),
 step("Locate one reliable object","Filter tiny specks by area. Reject ambiguous frames instead of picking the first contour. Moments sum pixel weights and their coordinates. Dividing first moments by area gives the centre.",
 r#"shapes, _ = cv.findContours(mask, cv.RETR_EXTERNAL,
                            cv.CHAIN_APPROX_SIMPLE)
dots = [c for c in shapes if cv.contourArea(c) > 100]
if len(dots) != 1:
    raise ValueError("Need one clear marker")
m = cv.moments(dots[0])
u, v = m["m10"]/m["m00"], m["m01"]/m["m00"]
x, y = (u-160)*.002, (120-v)*.002
print(u, v, x, y)"#,"The script returns (210, 95) px and (0.100, 0.050) m. Remove the circle and check that the script stops."),
 step("Test the handoff","Restore the circle. Use the table axes as an abstract XY plane in <a href='#lab1'>IK</a>. Set equal 1 m links, full limits and enter the result in metres. Round-trip the solution through FK. The lab’s vertical plane tests geometry only.","","The point is reachable with equal links. The default 1.2 m and 1 m links would exclude it because its radius is less than 0.2 m.")],
 fix:"If y is mirrored, check the image origin and the minus sign. Shadows or glare can merge regions. Inspect the binary mask before adjusting the threshold. Reject clipped markers and validate scale on a second known distance before using camera data.",
 challenge:"Move the dot to (110,145). Predict both signs before running the script. Add a second bright disk and verify rejection.",
 checks:["Inspect the threshold mask.","Recover the known centre.","Convert pixels to metres and test reach.","Reject an empty or ambiguous image."],
 lessons:&[14,16,19,21],links:&[("OpenCV · Thresholding","https://docs.opencv.org/4.x/d7/d4d/tutorial_py_thresholding.html"),("OpenCV · Moments and contours","https://docs.opencv.org/4.x/dd/d49/tutorial_py_contour_features.html")]
},
Project {
 short:"ROS 2 basics",title:"ROS 2 & RViz",
 goal:"Trace a topic from publisher to subscriber and animate a Xacro arm in RViz.",
 needs:"Use a terminal and read a coordinate frame. The ROS track starts here. Earlier hardware projects are optional.",prior:&[3],
 free:"Ubuntu 24.04 with ROS 2 Jazzy Desktop. Follow the Jazzy installation guide. Run source /opt/ros/jazzy/setup.bash in every terminal. Use the same ROS_DOMAIN_ID in all of them.",hardware:"",
 why:"Nodes are participants in a graph. Publishers send typed messages on a named topic and subscribers receive matching messages. A URDF describes links and joints. Xacro expands reusable XML into URDF. robot_state_publisher combines that tree with joint positions to publish frame transforms (TF) for RViz.",
 equation:"Period = 1 / rate\n10 Hz → 0.1 s per sample\nT_world,arm = T_world,base × T_base,arm(q)",
 experiment:("Publisher rate · Hz",1,50,10),
 steps:&[
 step("Trace a typed message","Install the model tools. Start the echo subscriber in terminal A. Start the publisher in B, then inspect endpoints from C. This practice topic has no connection to a motor. Ctrl+C stops each command.",
 r#"sudo apt install ros-jazzy-xacro ros-jazzy-joint-state-publisher-gui
# A
ros2 topic echo /goal std_msgs/msg/Float64
# B
ros2 topic pub -r 10 /goal std_msgs/msg/Float64 "{data: 0.6}"
# C
ros2 node list
ros2 topic info /goal -v
ros2 topic hz /goal"#,"Repeated 0.6 samples at roughly 10 Hz. The measured subscriber rate can vary with scheduling."),
 step("Describe a one-joint manipulator","Save this as arm.xacro. The fixed base supports a 0.4 m bar rotating about Z at one end. Its centre is halfway along local X. The mass is 1 kg. The inertia values approximate a uniform 0.4 × 0.04 × 0.04 m box about its centre. Keep this file for Gazebo.",
 r#"<robot name="bench" xmlns:xacro="http://www.ros.org/wiki/xacro">
  <xacro:property name="L" value="0.4"/>
  <link name="world"/>
  <link name="base">
    <visual><geometry><cylinder radius="0.06" length="0.1"/></geometry></visual>
    <collision><geometry><cylinder radius="0.06" length="0.1"/></geometry></collision>
    <inertial>
      <mass value="1"/>
      <inertia ixx="0.00173" iyy="0.00173" izz="0.0018" ixy="0" ixz="0" iyz="0"/>
    </inertial>
  </link>
  <joint name="anchor" type="fixed">
    <parent link="world"/><child link="base"/><origin xyz="0 0 0.05"/>
  </joint>
  <link name="arm">
    <visual>
      <origin xyz="${L/2} 0 0"/>
      <geometry><box size="${L} 0.04 0.04"/></geometry>
    </visual>
    <collision>
      <origin xyz="${L/2} 0 0"/>
      <geometry><box size="${L} 0.04 0.04"/></geometry>
    </collision>
    <inertial>
      <origin xyz="${L/2} 0 0"/><mass value="1"/>
      <inertia ixx="0.000267" iyy="0.013467" izz="0.013467" ixy="0" ixz="0" iyz="0"/>
    </inertial>
  </link>
  <joint name="shoulder" type="revolute">
    <parent link="base"/><child link="arm"/>
    <origin xyz="0 0 0.08"/><axis xyz="0 0 1"/>
    <limit lower="-1.57" upper="1.57" velocity="1" effort="10"/>
  </joint>
</robot>"#,"The shoulder origin is 0.13 m above world zero. The link at zero angle points along +X. Changing L would require updating inertia too."),
 step("View the chain","Expand Xacro in the file’s directory. Launch each long-running process separately. In RViz set Fixed Frame to world, add RobotModel with Description Topic /robot_description and add TF. Move the shoulder in the joint slider window.",
 r#"xacro arm.xacro > arm.urdf
# A
ros2 run robot_state_publisher robot_state_publisher --ros-args -p robot_description:="$(cat arm.urdf)"
# B
ros2 run joint_state_publisher_gui joint_state_publisher_gui
# C
rviz2
# D
ros2 topic echo /joint_states --once"#,"A changing shoulder angle in radians moves the bar around its pivot. RViz displays reported state without computing forces.")],
 fix:"No messages? Compare domain IDs, topic spelling, types and QoS compatibility. A blank model often means a missing transform. Check the fixed frame, /joint_states and the exact joint name. Source Jazzy again in new terminals.",
 challenge:"Change the goal rate to 5 Hz. Predict the period and compare it with ros2 topic hz. At q = π/4, estimate the bar tip in world coordinates.",
 checks:["Observe both endpoints of /goal.","Measure the publish rate.","Expand Xacro and identify the parent frame.","Match an RViz move to /joint_states."],
 lessons:&[1,14,16,23],links:&[("ROS 2 · Install Jazzy","https://docs.ros.org/en/jazzy/Installation/Ubuntu-Install-Debs.html"),("ROS 2 · Installation source","https://github.com/ros2/ros2_documentation/blob/jazzy/source/Installation/Ubuntu-Install-Debs.rst"),("ROS 2 · Topics tutorial source","https://github.com/ros2/ros2_documentation/blob/jazzy/source/Tutorials/Beginner-CLI-Tools/Understanding-ROS2-Topics/Understanding-ROS2-Topics.rst"),("ROS · URDF examples","https://github.com/ros/urdf_tutorial/tree/ros2"),("ROS 2 · Xacro tutorial","https://docs.ros.org/en/jazzy/Tutorials/Intermediate/URDF/Using-Xacro-to-Clean-Up-a-URDF-File.html"),("ROS 2 · Xacro source","https://github.com/ros2/ros2_documentation/blob/jazzy/source/Tutorials/Intermediate/URDF/Using-Xacro-to-Clean-Up-a-URDF-File.rst")]
},
Project {
 short:"Gazebo control",title:"Gazebo & ros2_control",
 goal:"Build a simulated manipulator and command its shoulder through a trajectory controller.",
 needs:"Use the arm.xacro model in level 7, or start from its model block directly. Know how to inspect a ROS topic. Stop RViz’s joint slider publisher first.",prior:&[7,5],
 free:"Jazzy Desktop on Ubuntu 24.04 with Gazebo Harmonic. Source Jazzy in each terminal and work in the folder containing arm.xacro. All commands here target simulation.",hardware:"",
 why:"Gazebo integrates the physics model. The gz_ros2_control plugin exposes simulated joints to a controller manager. A trajectory controller converts timed waypoints to joint commands. A broadcaster reports the simulated state so you can measure the difference.",
 equation:"Δq = q_goal − q_start\nmean speed = |Δq| / T\ne(t) = q_command(t) − q_measured(t)",
 experiment:("Duration · seconds, from rest at 0 rad",1,6,2),
 steps:&[
 step("Connect the simulated joint","Install the simulation packages with the first command below. Copy arm.xacro to sim.xacro. Insert the XML from the next step just before its closing robot tag. Matching joint names let the controller claim the position interface.",
 r#"sudo apt install ros-jazzy-ros-gz ros-jazzy-gz-ros2-control ros-jazzy-ros2-controllers ros-jazzy-ros2controlcli ros-jazzy-controller-manager
cp arm.xacro sim.xacro"#,"Keep arm.xacro intact for visualization. Use the Harmonic integration named gz_ros2_control. Older Gazebo Classic examples use a different plugin."),
 step("Declare the interfaces","The state interfaces return measurements. Only position is writable. Xacro resolves the controller file argument to an absolute path when you expand the model.",
 r#"  <xacro:arg name="config" default="controllers.yaml"/>
  <ros2_control name="BenchSystem" type="system">
    <hardware><plugin>gz_ros2_control/GazeboSimSystem</plugin></hardware>
    <joint name="shoulder">
      <command_interface name="position"/>
      <state_interface name="position"/>
      <state_interface name="velocity"/>
    </joint>
  </ros2_control>
  <gazebo>
    <plugin filename="libgz_ros2_control-system"
            name="gz_ros2_control::GazeboSimROS2ControlPlugin">
      <parameters>$(arg config)</parameters>
    </plugin>
  </gazebo>"#,"One simulated system and a controller manager supplied by the plugin. Avoid starting a second manager."),
 step("Configure the controller","Save controllers.yaml alongside sim.xacro. The manager registers two plugins. The arm controller’s own section binds it to shoulder. Spaces define the YAML nesting.",
 r#"controller_manager:
  ros__parameters:
    update_rate: 100
    joint_state_broadcaster:
      type: joint_state_broadcaster/JointStateBroadcaster
    arm_controller:
      type: joint_trajectory_controller/JointTrajectoryController
arm_controller:
  ros__parameters:
    joints: [shoulder]
    command_interfaces: [position]
    state_interfaces: [position, velocity]"#,"The requested control interval is 10 ms. The trajectory topic belongs to arm_controller."),
 step("Spawn the arm and activate control","Expand the model. Start the state publisher in A and an empty, running world in B. From C spawn the description, then wait for the controller manager before loading both controllers.",
 r#"xacro sim.xacro config:="$PWD/controllers.yaml" > sim.urdf
# A
ros2 run robot_state_publisher robot_state_publisher --ros-args -p robot_description:="$(cat sim.urdf)"
# B
ros2 launch ros_gz_sim gz_sim.launch.py gz_args:="-r empty.sdf"
# C
ros2 run ros_gz_sim create -name bench -topic robot_description
ros2 run controller_manager spawner joint_state_broadcaster
ros2 run controller_manager spawner arm_controller
ros2 control list_controllers"#,"Zoom in at the origin. The base stays fixed and both controllers report active."),
 step("Send a timed goal","Verify the initial state is near zero. Send one waypoint at 0.6 rad over two seconds. Observe /joint_states in another terminal during motion. Stop echo with Ctrl+C after it settles.",
 r#"# D
ros2 topic echo /joint_states
# C
ros2 topic pub --once /arm_controller/joint_trajectory trajectory_msgs/msg/JointTrajectory \
"{joint_names: [shoulder], points: [{positions: [0.6], time_from_start: {sec: 2}}]}"#,"The arm turns about 34.4° in the positive direction. Compare final position with 0.6 rad and log the residual. A successful publish alone cannot confirm motion.")],
 fix:"If spawning waits forever, check /robot_description and the Gazebo plugin log. For inactive control, inspect ros2 control list_hardware_interfaces and the expanded YAML path. Check that physics is running and only the broadcaster publishes joint states.",
 challenge:"Return to zero over four seconds. Compare the mean speed and final error. Add a midpoint waypoint with increasing time_from_start and predict both segment speeds.",
 checks:["Spawn the anchored arm.","Confirm two active controllers.","Observe a 0.6 rad goal in joint states.","Measure the return error."],
 lessons:&[1,23,24,31],links:&[("ros2_control · Gazebo setup","https://control.ros.org/jazzy/doc/gz_ros2_control/doc/index.html"),("ROS 2 · Trajectory controller","https://control.ros.org/jazzy/doc/ros2_controllers/joint_trajectory_controller/doc/userdoc.html"),("Gazebo · Spawn a model","https://gazebosim.org/docs/harmonic/ros2_spawn_model/"),("Gazebo · Jazzy examples","https://github.com/ros-controls/gz_ros2_control/tree/jazzy/gz_ros2_control_demos")]
},
Project {
 short:"Pick-and-place",title:"Vision-guided pick-and-place",
 goal:"Use a detected marker to plan, inspect and execute a simulated pick with MoveIt 2.",
 needs:"Combine a calibrated point, ROS topics and a working simulation environment. Use the MoveIt tutorial Panda and gripper for this capstone. The one-axis bench arm cannot perform a spatial grasp.",prior:&[6,7,8],
 free:"Ubuntu 24.04, Jazzy, Python vision setup from level 6, MoveIt 2 tutorials and MoveIt Task Constructor (MTC). Follow Getting Started for the main tutorial workspace and use Jazzy binaries for MTC as in the linked guide. No physical robot or camera.",hardware:"",
 why:"A planner needs an object in its world frame, a grasp, a destination and collision geometry. MTC links smaller stages and checks that their solutions connect. Our mock camera frame is parallel to world with a known translation. For a quick planar screen, approximate two footprints with radii 20 and 30 mm. The full planner must still check all links and the carried object.",
 equation:"p_world = R p_table + t, here R = I\nt_xy = (0.40, −0.30) m\ngap = centre distance − (20 + 30) mm\nRequire gap > 10 mm in this example",
 experiment:("Footprint centre distance · mm",20,130,80),
 steps:&[
 step("Establish a known plan","Follow the linked MTC tutorial to create its mtc_tutorial package with the full pick-and-place stages. Build with colcon in ws_moveit and source install/setup.bash in each terminal. Stop the previous Gazebo exercise. Launch the tutorial environment in A. Use the stock demo in B first, with simulated controllers only.",
 r#"# A
ros2 launch moveit2_tutorials mtc_demo.launch.py
# B
ros2 launch moveit2_tutorials pick_place_demo.launch.py"#,"RViz shows a Panda and the demo cylinder. Inspect the Motion Planning Tasks panel for approach, grasp, attach, lift, transfer, lower, release, detach and retreat. Restart the demo environment before testing changes."),
 step("Turn pixels into a world pose","Append this block to the level 6 marker.py. It uses that script’s detection, including its one-marker check. Choose a small test region around the tutorial cylinder. The synthetic marker gives XY only. Keep the example’s upright cylinder geometry, height and grasp orientation assumptions. The last line prints ROS parameter assignments.",
 r#"wx, wy = .40 + x, -.30 + y
if not (.45 <= wx <= .55 and -.30 <= wy <= -.20):
    raise ValueError("Outside the calibrated patch")
print(f"pick_x:={wx:.6f} pick_y:={wy:.6f}")"#,"The known dot produces (0.50, −0.25) m in world. Moving it 10 pixels right moves x by 0.020 m. Test a blank image before continuing."),
 step("Pass the detection into MTC","In your local mtc_tutorial node’s setupPlanningScene, replace the two fixed pose.position assignments with this C++ fragment. Keep object.header.frame_id set to world. Add the cmath and stdexcept headers. The tutorial’s node options automatically declare overridden parameters. Missing inputs must stop the run. For initial inspection, return after publishing the planned solution, before task_.execute.",
 r#"const double x = node_->get_parameter("pick_x").as_double();
const double y = node_->get_parameter("pick_y").as_double();
if (!std::isfinite(x) || !std::isfinite(y) ||
    x < .45 || x > .55 || y < -.30 || y > -.20)
  throw std::runtime_error("Invalid simulated pick point");
pose.position.x = x;
pose.position.y = y;"#,"The scene object now depends on the supplied observation. Grasp generation uses the object frame. Keep the tutorial’s place target and explicitly check whether its frame is object-relative or world-fixed."),
 step("Plan, obstruct and retry","In pick_place_demo.launch.py, indent this fragment inside generate_launch_description before the node definition. Append pick to the mtc_node parameters list alongside the MoveIt config. Insert *inputs at the start of the action list passed to LaunchDescription. Rebuild from ws_moveit with colcon build --packages-select mtc_tutorial and source install/setup.bash. Restart A. Run the shell block below in B.",
 r#"from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.parameter_descriptions import ParameterValue
inputs = [DeclareLaunchArgument(k) for k in ("pick_x", "pick_y")]
pick = {key: ParameterValue(LaunchConfiguration(key), value_type=float)
        for key in ("pick_x", "pick_y")}"#,"The launch file now requires both coordinates. Add a collision box via RViz’s Planning Scene tools across the transfer path, publish the scene and inspect the plan. Leave collision checks enabled except intended gripper contact."),
 step("Run the simulated cycle","Run from the directory containing marker.py and use the Python interpreter with OpenCV. Run in a sourced terminal. The shell stops on failed detection before launching a new task. Compare the plan with and without the box. Only after inspection, restore the tutorial’s simulated execute call, rebuild, source and rerun in a fresh demo scene.",
 r#"run_pick() {
  local observation px py
  observation=$(python3 marker.py) || return 1
  read -r px py <<< "$(printf '%s\n' "$observation" | tail -n 1)"
  ros2 launch mtc_tutorial pick_place_demo.launch.py "$px" "$py"
}
run_pick"#,"Expect a detour or a failed planning stage when blocked. In a clear scene verify that the cylinder follows the gripper after attachment, remains at the destination after release and is clear of the retreat path. This is planning-scene execution, without simulated grasp forces.")],
 fix:"No solutions? Inspect the first failing stage, frame name, reach, gripper opening and obstacle geometry. A cylinder left behind during transfer often means a missing attach stage. If coordinates never change, check you launched your rebuilt mtc_tutorial package and supplied parameters to mtc_node.",
 challenge:"Move the marker to (220,95), rerun from a fresh scene and compare the new grasp with the original. Then move it outside the calibrated patch. Explain why the latter trial should produce no plan.",
 checks:["Reproduce the reference cylinder pose from pixels.","Block a missing or out-of-patch observation.","Inspect a collision detour or rejected plan.","Verify simulated attachment, release and retreat."],
 lessons:&[11,16,19,21,22],links:&[("MoveIt 2 · Getting started","https://moveit.picknik.ai/main/doc/tutorials/getting_started/getting_started.html"),("MoveIt · Task Constructor pick and place","https://moveit.picknik.ai/main/doc/tutorials/pick_and_place_with_moveit_task_constructor/pick_and_place_with_moveit_task_constructor.html"),("OpenCV · Marker moments","https://docs.opencv.org/4.x/dd/d49/tutorial_py_contour_features.html")]
}
];
