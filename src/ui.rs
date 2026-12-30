use crate::{icons::icon, lab::*, lessons::*, robot::*};
use glam::{DMat4, DVec2 as V};
use std::f64::consts::PI;
use std::fmt::Write;
pub fn button(id: &str, ico: &str, text: &str, class: &str) -> String {
    let i = if ico.is_empty() {
        String::new()
    } else {
        icon(ico)
    };
    let state = if id.starts_with("tab")
        || id.starts_with("branch")
        || matches!(id, "required" | "drive")
    {
        if class == "active" {
            " aria-pressed='true'"
        } else {
            " aria-pressed='false'"
        }
    } else if class == "active" {
        " aria-current='page'"
    } else {
        ""
    };
    format!("<button data-act='{id}' class='{class}'{state}>{i}{text}</button>")
}
pub fn small(id: &str, ico: &str, title: &str) -> String {
    format!(
        "<button class='square' data-act='{id}' title='{title}' aria-label='{title}'>{}</button>",
        icon(ico)
    )
}
pub fn active(b: bool) -> &'static str {
    if b {
        "active"
    } else {
        ""
    }
}
pub fn nav(
    page: Page,
    done: u64,
    saved: u64,
    projects: crate::roadmap::Progress,
    has_location: bool,
) -> String {
    let mut s = String::new();
    for (i, (ico, t)) in [
        ("book", "Textbook"),
        (
            "cube",
            "<span class='nav-long'>Simulation lab</span><span class='nav-short'>Lab</span>",
        ),
        ("route", "Projects"),
        ("cap", "Revision"),
        ("check", "Progress"),
    ]
    .iter()
    .enumerate()
    {
        s += &button(
            ["learn0", "lab0", "roadmap", "review0", "completion"][i],
            ico,
            t,
            active(
                i == match page {
                    Page::Lab(_) => 1,
                    Page::Learn(_) => 0,
                    Page::Roadmap(_) => 2,
                    Page::Review(_) => 3,
                    _ => 4,
                },
            ),
        )
    }
    let mut side = String::new();
    match page {
        Page::Roadmap(selected) => {
            side += "<h5>Project Roadmap</h5>";
            side += &button(
                "roadmap",
                "route",
                "All projects",
                active(selected.is_none()),
            );
            for (i, project) in crate::roadmap::PROJECTS.iter().enumerate() {
                if i % 3 == 0 {
                    write!(side, "<h5>{}</h5>", crate::roadmap::TRACKS[i / 3]).unwrap();
                }
                let mark = projects.mark(i);
                side += &button(
                    &format!("project{}", i + 1),
                    "",
                    &format!(
                        "<span class='num' id='level{i}'>{mark}</span>{}",
                        project.short
                    ),
                    active(selected == Some(i)),
                );
            }
        }
        Page::Completion | Page::Assessment | Page::Certificate => {
            side += "<h5>Course</h5>";
            for (route, id, ico, title) in [
                (Page::Completion, "completion", "plot", "Course Completion"),
                (Page::Assessment, "assessment", "check", "Final assessment"),
                (Page::Certificate, "certificate", "cap", "Certificate"),
            ] {
                side += &button(id, ico, title, active(page == route));
            }
        }
        Page::Lab(m) => {
            side += "<h5>Lab mode</h5>";
            for (i, t) in MODES.iter().enumerate() {
                side += &button(
                    &format!("lab{i}"),
                    ["fk", "ik", "jac", "dyn"][i],
                    t,
                    active(i == m),
                )
            }
            side += "<hr><h5>Display</h5><div id='switches'></div>";
        }
        Page::Learn(j) => {
            for (i, l) in LESSONS.iter().enumerate() {
                if let Some(t) = module(i) {
                    write!(side, "<h5>{t}</h5>").unwrap()
                }
                let mark = if done >> i & 1 == 1 {
                    "✓".to_string()
                } else {
                    format!("{:02}", i + 1)
                };
                side += &button(
                    &format!("learn{i}"),
                    "",
                    &format!("<span class='num'>{mark}</span>{}", l.title),
                    active(j == i),
                )
            }
        }
        Page::Review(j) => {
            side += "<h5>Revision</h5>";
            for (i, t) in REVIEWS.iter().enumerate() {
                side += &button(
                    &format!("review{i}"),
                    ["book", "grid", "jac", "plot", "cap", "save", "check"][i],
                    t,
                    active(i == j),
                )
            }
        }
    }
    let n = done.count_ones();
    let count = LESSONS.len();
    format!("<header>{}<button class='brand' data-act='lab0'><img width='36' height='36' alt='' src='./arm.svg'>Manipulator Lab</button><nav>{s}</nav><div class='tools'>{}<i></i>{}</div></header>
 <aside><div class='side' id='side-anchor'>{side}</div><div class='progress'><div class='row'>Course progress<b id='progress-count'>{n} / {count}</b></div><div class='meter'><div id='progress-bar' style='width:{}%'></div></div>{}{}</div></aside>",
 small("menu","menu","Menu"),small("review5","save",&format!("Bookmarks ({})",saved.count_ones())),small("help","help","Getting started"),100*n as usize/count,button("resume","book",if n>0{"Continue learning"}else{"Start learning"},""),if has_location{button("last-session","route","Resume Last Session","")}else{String::new()})
}
pub fn switches(l: &Lab) -> String {
    ["Link labels","Coordinate frames","Joint axes","Workspace"].iter().enumerate().map(|(i,t)|
 format!("<button data-act='switch{i}' role='switch' aria-checked='{}'>{t}<span class='toggle'></span></button>",l.show[i])).collect()
}
pub fn viewport(play: bool) -> String {
    let playback = if play {
        format!("<div class='playback'>{}{}{}<select id='speed' aria-label='Playback speed'><option value='0.1'>0.1×</option><option value='0.25'>0.25×</option><option value='0.5'>0.5×</option><option value='1' selected>1×</option></select><code id='clock'>0.00 s</code><span class='hint'>{} Drag to orbit · Shift + drag to pan</span></div>",small("play","play","Play"),small("step","step","Single step"),small("rewind","reset","Rewind"),icon("mouse"))
    } else {
        String::new()
    };
    format!("<div class='stage card'><div id='viewport'><canvas id='canvas' tabindex='0' aria-label='Interactive 3D robot. Arrow keys orbit, Shift and arrows pan, plus and minus zoom, Home resets.'></canvas><div id='overlay' aria-hidden='true'></div>
 <div class='viewbar'><span>{}<select id='camera' aria-label='Camera view'><option>Perspective</option><option>Front</option><option>Side</option><option>Top</option></select></span>{}</div>
 <div class='zoom'>{}{}{}</div></div><div id='notice' role='status'></div>{playback}</div>",icon("cube"),small("expand","expand","Expand view"),small("plus","plus","Zoom in"),small("minus","minus","Zoom out"),small("fit","fit","Reset camera"))
}
pub fn field(
    id: &str,
    label: &str,
    value: f64,
    (lo, hi): (f64, f64),
    step: f64,
    unit: &str,
    css: &str,
) -> String {
    let fill = (100. * (value - lo) / (hi - lo)).clamp(0., 100.);
    let precision = if step >= 1. {
        1
    } else if step >= 0.01 {
        2
    } else {
        3
    };
    format!("<div class='field {css}'><label for='n{id}'>{label}</label><div class='number'><input id='n{id}' aria-label='{label} ({unit})' aria-describedby='error-{id}' type='number' step='any' min='{lo}' max='{hi}' value='{value:.precision$}'><span>{unit}</span></div><input aria-label='{label} slider ({unit})' type='range' id='r{id}' min='{lo}' max='{hi}' value='{value}' step='{step}' style='--fill:{fill}%'><span class='error' id='error-{id}'></span></div>")
}
fn pair(prefix: &str, names: [&str; 2], v: V, min: f64, max: f64, step: f64, unit: &str) -> String {
    (0..2)
        .map(|i| {
            field(
                &format!("{prefix}{i}"),
                names[i],
                v[i],
                (min, max),
                step,
                unit,
                if i == 0 { "" } else { "orange" },
            )
        })
        .collect()
}
pub fn controls(l: &Lab, lesson: Option<usize>) -> String {
    let m = l.mode;
    let a = l.arm;
    let mut s = String::new();
    if let Some(i @ 1..=13) = lesson {
        return crate::demos::controls(i, l.demo);
    }
    if m == 1 {
        s+="<h4>Target position</h4><p class='sub'>Drag the green target or enter coordinates. Choose Front for precise placement.</p>";
        s += &pair("p", ["Target x", "Target y"], l.target, -4., 4., 0.01, "m");
        s += "<div id='branches'></div>";
    } else {
        s += "<h4>Joint angles</h4>";
        for i in 0..2 {
            s += &field(
                &format!("q{i}"),
                ["Shoulder θ₁", "Elbow θ₂"][i],
                l.motion.q[i].to_degrees(),
                (a.lo[i].to_degrees(), a.hi[i].to_degrees()),
                0.1,
                "°",
                if i == 0 { "joint" } else { "joint orange" },
            )
        }
    }
    if m == 3 {
        s += &format!(
            "<h4>Motion</h4><div class='segment'>{}{}</div>",
            button("required", "", "Required τ", active(!l.drive)),
            button("drive", "", "Apply τ", active(l.drive))
        );
        if l.drive {
            s += &pair(
                "t",
                ["Drive τ₁", "Drive τ₂"],
                l.applied,
                -l.applied.abs().max_element().ceil().max(100.),
                l.applied.abs().max_element().ceil().max(100.),
                0.1,
                "N·m",
            );
            s += &button("compensate", "", "Balance gravity at rest", "outline")
        } else {
            s += &pair(
                "a",
                ["Acceleration 1", "Acceleration 2"],
                l.desired,
                -10.,
                10.,
                0.01,
                "rad/s²",
            )
        }
        s += &pair(
            "v",
            ["Velocity 1", "Velocity 2"],
            l.motion.v,
            -100.,
            100.,
            0.01,
            "rad/s",
        );
        s += "<h4>Inertial properties</h4>";
        s += &pair("m", ["Mass 1", "Mass 2"], a.mass, 0.1, 10., 0.01, "kg");
        for i in 0..2 {
            s += &field(
                &format!("c{i}"),
                ["CoM 1", "CoM 2"][i],
                a.com[i],
                (0., a.l[i]),
                0.01,
                "m",
                "",
            )
        }
        s += &pair(
            "i",
            ["Inertia 1", "Inertia 2"],
            a.inertia,
            0.01,
            3.,
            0.001,
            "kg·m²",
        );
        s += &field("load", "Payload", a.payload, (0., 8.), 0.01, "kg", "");
        s += &field("g", "Gravity", a.gravity, (0., 20.), 0.01, "m/s²", "");
    }
    if m == 2 {
        s += "<h4>Joint rates</h4>";
        s += &pair(
            "v",
            ["Velocity 1", "Velocity 2"],
            l.motion.v,
            -5.,
            5.,
            0.01,
            "rad/s",
        )
    }
    if matches!(lesson, Some(14..=17)) {
        s += "<h4>Standard DH</h4>";
        s += &pair("d", ["Offset d₁", "Offset d₂"], l.dh_d, -1., 1., 0.01, "m");
        s += &pair(
            "tw",
            ["Twist α₁", "Twist α₂"],
            l.twist * 180. / PI,
            -180.,
            180.,
            1.,
            "°",
        );
    }
    s += "<h4>Link lengths</h4>";
    s += &pair(
        "l",
        ["Link 1   L₁", "Link 2   L₂"],
        a.l,
        0.35,
        2.,
        0.01,
        "m",
    );
    s += "<details id='limits'><summary>Joint limits</summary>";
    for i in 0..2 {
        s += &field(
            &format!("lo{i}"),
            ["Min θ₁", "Min θ₂"][i],
            a.lo[i].to_degrees(),
            (-180., 179.),
            1.,
            "°",
            "",
        );
        s += &field(
            &format!("hi{i}"),
            ["Max θ₁", "Max θ₂"][i],
            a.hi[i].to_degrees(),
            (-179., 180.),
            1.,
            "°",
            "",
        );
    }
    s += "</details><p class='sub'>XY plane · +Y up · Gravity along −Y</p>";
    s
}
pub fn branches(l: &Lab) -> String {
    match l.arm.ik(l.target) {
        Ik::Pair(b) => b
            .iter()
            .enumerate()
            .map(|(i, s)| {
                button(
                    &format!("branch{i}"),
                    "",
                    &format!(
                        "{} <code>{:.1}°, {:.1}° {}</code>",
                        ["Elbow up", "Elbow down"][i],
                        s.q.x.to_degrees(),
                        s.q.y.to_degrees(),
                        if s.allowed { "" } else { "· limit" }
                    ),
                    active(i == l.branch),
                )
            })
            .collect(),
        Ik::Outside => "No geometric solution".into(),
        Ik::Family => "Infinitely many shoulder angles at full fold".into(),
    }
}
pub fn matrix(name: &str, m: DMat4) -> String {
    let mut s = format!("<div><b>{name}</b><div class='matrix'>");
    for i in 0..4 {
        for j in 0..4 {
            let v = m.col(j)[i];
            write!(
                s,
                "<code>{:.3}</code>",
                if v.abs() < 0.0005 { 0. } else { v }
            )
            .unwrap()
        }
    }
    s += "</div></div>";
    s
}
pub fn dh_table(l: &Lab) -> String {
    let mut s =
        "<table><tr><th>Link</th><th>θ (°)</th><th>d (m)</th><th>a (m)</th><th>α (°)</th></tr>"
            .to_string();
    for i in 0..2 {
        write!(
            s,
            "<tr><td data-label='Link'>{}</td><td data-label='θ (°)'>{:.2}</td><td data-label='d (m)'>{:.2}</td><td data-label='a (m)'>{:.2}</td><td data-label='α (°)'>{:.2}</td></tr>",
            i + 1,
            l.motion.q[i].to_degrees(),
            l.dh_d[i],
            l.arm.l[i],
            l.twist[i].to_degrees()
        )
        .unwrap()
    }
    s += "</table>";
    s
}
pub fn tabs(m: usize, t: usize) -> String {
    let options = [
        "Live data",
        "DH table",
        "Transforms",
        "Motion plots",
        "Torque terms",
    ];
    let mut s = String::new();
    for (i, title) in options.iter().enumerate().take(if m == 3 { 5 } else { 4 }) {
        s += &button(
            &format!("tab{i}"),
            ["dyn", "grid", "jac", "plot", "sliders"][i],
            title,
            active(t == i),
        )
    }
    s
}
fn readout(name: &str, v: f64, u: &str) -> String {
    format!("<div><span>{name}</span><strong>{v:.3} <small>{u}</small></strong></div>")
}
pub fn jac(l: &Lab) -> String {
    let j = l.arm.jac(l.motion.q);
    let v = j * l.motion.v;
    format!("<div class='jac'><div><b>Jacobian J</b><div class='matrix two'><code>{:.3}</code><code>{:.3}</code><code>{:.3}</code><code>{:.3}</code></div></div>{}{}{}</div>",j.x_axis.x,j.y_axis.x,j.x_axis.y,j.y_axis.y,readout("det J",j.determinant(),"m²"),readout("ẋ",v.x,"m/s"),readout("ẏ",v.y,"m/s"))
}
pub fn data(l: &Lab, t: usize) -> String {
    let q = l.motion.q;
    let p = l.arm.fk(q);
    match t {
        1 => dh_table(l),
        2 => format!(
            "<div class='matrices'>{}</div>",
            l.matrices()
                .into_iter()
                .zip(["⁰T₁ = A₁", "¹T₂ = A₂", "⁰T₂ = A₁ A₂"])
                .map(|(m, n)| matrix(n, m))
                .collect::<String>()
        ),
        3 => plots(l),
        4 => term_bars(l),
        _ if l.mode == 2 => jac(l),
        _ if l.mode == 3 => terms(l),
        _ => format!(
            "<div class='readouts'>{}{}{}{}</div>",
            readout("Position X", p.x, "m"),
            readout("Position Y", p.y, "m"),
            readout("Orientation φ", (q.x + q.y).to_degrees(), "°"),
            readout("det J", l.arm.jac(q).determinant(), "m²")
        ),
    }
}
fn term_bars(l: &Lab) -> String {
    let d = l.sample().values;
    let peak = d[3..]
        .iter()
        .map(|x| x.abs().max_element())
        .fold(0.01, f64::max);
    let mut s="<p class='sub'>Signed contributions in N·m · All bars share a scale centred on zero.</p><div class='graphs'>".to_string();
    for j in 0..2 {
        write!(s, "<div class='graph'><b>Joint {}</b>", j + 1).unwrap();
        for (i, label, color) in [
            (4, "Inertia", "#629fff"),
            (5, "Velocity", "#ffa55c"),
            (6, "Gravity", "#49dcb9"),
            (3, "Total", "#e2e8f5"),
        ] {
            let v = d[i][j];
            let width = 49. * v.abs() / peak;
            let left = if v < 0. { 50. - width } else { 50. };
            write!(s,"<div class='bar'><span>{label}</span><div><i style='background:{color};left:{left}%;width:{width}%'></i></div><code>{v:.3}</code></div>").unwrap();
        }
        s += "</div>"
    }
    s += "</div>";
    s
}
pub fn terms(l: &Lab) -> String {
    let d = l.sample().values;
    let mut s = "<table><tr><th>N·m</th><th>M q̈</th><th>C q̇</th><th>G</th><th>Total τ</th></tr>"
        .to_string();
    for j in 0..2 {
        write!(
            s,
            "<tr><th data-label='N·m'>J{}</th><td data-label='M q̈'>{:.3}</td><td data-label='C q̇'>{:.3}</td><td data-label='G'>{:.3}</td><td data-label='Total τ'>{:.3}</td></tr>",
            j + 1,
            d[4][j],
            d[5][j],
            d[6][j],
            d[3][j]
        )
        .unwrap()
    }
    s += "</table>";
    s
}
fn graph(l: &Lab, name: &str, series: &[(usize, usize)], cols: &[&str]) -> String {
    let current = l.sample();
    let peak = l
        .samples
        .iter()
        .chain([&current])
        .flat_map(|s| series.iter().map(move |&(a, b)| s.values[a][b].abs()))
        .fold(0.01, f64::max)
        * 1.1;
    let start = l.samples.front().map_or(0., |s| s.time);
    let span = (l.t - start).max(0.5);
    let scale = if peak >= 1000. {
        format!("{peak:.1e}")
    } else {
        format!("{peak:.2}")
    };
    let mut s=format!("<div class='graph'><b>{name}</b><svg viewBox='0 0 320 120' role='img' aria-label='{name}'><path d='M68 8V106M68 57H318M68 9H318M68 105H318' stroke='#374559' fill='none'/><text x='0' y='13'>{scale}</text><text y='106'>−{scale}</text><text x='66' y='119'>{start:.1}s</text><text x='318' text-anchor='end' y='119'>{:.1}s</text>",start+span);
    for (i, &(a, b)) in series.iter().enumerate() {
        let pos = |p: &Sample| {
            (
                68. + (p.time - start) * 248. / span,
                57. - 48. * p.values[a][b] / peak,
            )
        };
        write!(
            s,
            "<polyline stroke='{}' stroke-width='1.6' fill='none' points='",
            cols[i]
        )
        .unwrap();
        for p in l.samples.iter().take_while(|s| s.time < current.time) {
            let (x, y) = pos(p);
            write!(s, "{x:.1},{y:.1} ").unwrap()
        }
        let (x, y) = pos(&current);
        write!(
            s,
            "{x},{y}'/><circle cx='{x}' cy='{y}' r='2.2' fill='{}'/>",
            cols[i]
        )
        .unwrap()
    }
    s += "</svg></div>";
    s
}
pub fn plots(l: &Lab) -> String {
    let colors = ["#629fff", "#ffa55c", "#49dcb9", "#e2e8f5"];
    let mut s="<p class='sub'><b class='blue'>● J1</b>　<b class='gold'>● J2</b>　Time (s) · Play or step to collect samples</p><div class='graphs'>".to_string();
    for (i, n) in [
        "Angle · rad",
        "Velocity · rad/s",
        "Acceleration · rad/s²",
        "Torque · N·m",
    ]
    .iter()
    .enumerate()
    {
        s += &graph(l, n, &[(i, 0), (i, 1)], &colors)
    }
    if l.mode == 3 {
        s+="</div><p><b class='blue'>● Inertia</b>　<b class='gold'>● Velocity coupling</b>　<b class='mint'>● Gravity</b>　● Total</p><div class='graphs'>";
        for j in 0..2 {
            s += &graph(
                l,
                ["J1 terms · N·m", "J2 terms · N·m"][j],
                &[(4, j), (5, j), (6, j), (3, j)],
                &colors,
            )
        }
    }
    s += "</div>";
    s
}
