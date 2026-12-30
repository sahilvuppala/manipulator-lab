//! Independent, optional project work. Each level owns four consecutive bits.
mod diagrams;
mod projects;
pub use projects::PROJECTS;
use std::fmt::Write;

pub const TRACKS: [&str; 3] = ["Foundations", "Motion & sensing", "ROS 2 & autonomy"];
pub const KEY: &str = "projects.v1";
pub const CHECKS: usize = 4;
type Text = &'static str;
struct Step {
    title: Text,
    body: Text,
    code: Text,
    result: Text,
}
const fn step(title: Text, body: Text, code: Text, result: Text) -> Step {
    Step {
        title,
        body,
        code,
        result,
    }
}
pub struct Project {
    pub short: Text,
    title: Text,
    goal: Text,
    needs: Text,
    prior: &'static [usize],
    free: Text,
    hardware: Text,
    why: Text,
    equation: Text,
    experiment: (Text, i32, i32, i32),
    steps: &'static [Step],
    fix: Text,
    challenge: Text,
    checks: [Text; CHECKS],
    lessons: &'static [usize],
    links: &'static [(Text, Text)],
}

#[derive(Default, Copy, Clone)]
pub struct Progress(u64);
impl Progress {
    pub fn read(s: Option<&str>) -> Self {
        Self(
            s.and_then(|v| v.parse().ok())
                .filter(|v: &u64| *v < (1 << (PROJECTS.len() * CHECKS)))
                .unwrap_or(0),
        )
    }
    pub fn bits(self) -> u64 {
        self.0
    }
    pub fn set(&mut self, i: usize, j: usize, checked: bool) {
        let bit = 1 << (i * CHECKS + j);
        if checked {
            self.0 |= bit
        } else {
            self.0 &= !bit
        }
    }
    fn checked(self, i: usize, j: usize) -> bool {
        self.0 >> (i * CHECKS + j) & 1 == 1
    }
    fn count(self, i: usize) -> usize {
        (0..CHECKS).filter(|j| self.checked(i, *j)).count()
    }
    pub fn mark(self, i: usize) -> String {
        if self.count(i) == CHECKS {
            "✓".into()
        } else {
            format!("{:02}", i + 1)
        }
    }
    pub fn status(self, i: usize) -> String {
        let n = self.count(i);
        if n == CHECKS {
            "4/4 · Complete".into()
        } else {
            format!("{n}/{CHECKS} checks")
        }
    }
    fn next(self) -> Option<usize> {
        let levels = 0..PROJECTS.len();
        levels
            .clone()
            .find(|&i| (1..CHECKS).contains(&self.count(i)))
            .or_else(|| levels.into_iter().find(|&i| self.count(i) == 0))
    }
}

pub fn fill(i: usize, v: f64) -> String {
    let (_, lo, hi, _) = PROJECTS[i].experiment;
    format!("--fill:{}%", 100. * (v - lo as f64) / (hi - lo) as f64)
}
pub fn prediction(i: usize, v: f64) -> String {
    let arm = crate::robot::Arm {
        l: glam::DVec2::ONE,
        ..Default::default()
    };
    match i {
        0 => format!(
            "{v}° → {:.0} µs high · {:.2}% duty",
            1000. + v * 1000. / 180.,
            (1000. + v * 1000. / 180.) / 200.
        ),
        1 => format!("ADC {v} → {}° command", 70 + v as i32 * 40 / 1023),
        2 => {
            let p = arm.fk(glam::DVec2::new(0., v.to_radians()));
            format!("Elbow {v}° → ({:.3}, {:.3}) m", p.x, p.y)
        }
        3 => {
            let x = v / 100.;
            match arm.ik(glam::DVec2::new(x, 1.)) {
                crate::robot::Ik::Pair([a, b]) => format!(
                    "x = {x:.2} m → elbows {:.1}° or {:.1}°",
                    a.q.y.to_degrees(),
                    b.q.y.to_degrees()
                ),
                _ => format!("x = {x:.2} m → unreachable"),
            }
        }
        4 => {
            let s = v / 100.;
            format!(
                "t = {:.2} s → {:.1}° · {:.1}°/s",
                2. * s,
                70. + 40. * s * s * (3. - 2. * s),
                120. * s * (1. - s)
            )
        }
        5 => format!("u = {v} px → x = {:.3} m", (v - 160.) * 0.002),
        6 => format!("{v} Hz → {:.1} ms between messages", 1000. / v),
        7 => format!("0.6 rad in {v} s → {:.3} rad/s mean", 0.6 / v),
        _ => format!(
            "{v} mm centre distance → {:.0} mm gap · {}",
            v - 50.,
            if v > 60. {
                "passes 10 mm screen"
            } else {
                "reject path"
            }
        ),
    }
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn overview(progress: Progress) -> String {
    let completed = (0..PROJECTS.len())
        .filter(|i| progress.count(*i) == CHECKS)
        .count();
    let checked = progress.bits().count_ones();
    let mut s=format!("<div class='road'><div class='road-head'><div><div class='eyebrow'><span></span>Hands-on learning · V1.4</div><h1>Project Roadmap</h1><p>From a single servo to autonomous pick-and-place. Start at any level.</p></div>
    <div class='trip'><div class='row'><b>{completed} of 9 projects</b><span>{checked}/36 checks</span></div><div class='meter'><div style='width:{}%'></div></div>",checked*100/36);
    if let Some(i) = progress.next() {
        write!(
            s,
            "<a href='#project{}'>{} level {:02} · {} →</a>",
            i + 1,
            if progress.count(i) > 0 {
                "Resume"
            } else {
                "Start"
            },
            i + 1,
            PROJECTS[i].short
        )
        .unwrap();
    } else {
        s += "<b class='mint'>All projects complete</b>"
    }
    s+="</div></div><p class='road-note'>Every level has a free simulation path. Checks stay in this browser and are optional for the fundamentals certificate.</p>";
    for (t, track) in TRACKS.iter().enumerate() {
        write!(s,"<section class='track tone{t}'><h2><span>0{}</span>{track}</h2><div class='project-grid'>",t+1).unwrap();
        for (i, p) in PROJECTS.iter().enumerate().skip(t * 3).take(3) {
            let n = i + 1;
            write!(s,"<a class='project-card' href='#project{n}'><div class='blueprint'><b>Level {n:02}</b>{}</div><div class='project-copy'><h3>{}</h3><p>{}</p></div><div class='foot'><span>{}</span><b>{} →</b></div></a>",diagrams::draw(i),p.title,p.goal,progress.status(i),match progress.count(i){0=>"Start",CHECKS=>"Review",_=>"Resume"}).unwrap();
        }
        s += "</div></section>";
    }
    s + "</div>"
}
pub fn guide(i: usize, progress: Progress, lesson_title: impl Fn(usize) -> Text) -> String {
    let p = &PROJECTS[i];
    let n = i + 1;
    let mut s=format!("<div class='road tone{}'><div class='crumb'><a href='#roadmap'>← All projects</a> / {} / Level {n:02}</div><h1>{}</h1><p class='goal'>{}</p><div class='project-layout'><div class='instructions'><section class='sheet'><h2>Before you start</h2><p>{}</p>",i/3,TRACKS[i/3],p.title,p.goal,p.needs);
    if !p.prior.is_empty() {
        s += "<div class='references'>Suggested first";
        for &j in p.prior {
            write!(
                s,
                "<a href='#project{j}'>L{j} · {}</a>",
                PROJECTS[j - 1].short
            )
            .unwrap();
        }
        s += "</div>";
    }
    write!(
        s,
        "<p><b>Free path</b> · {}</p><p><b>{}</b> · {}</p></section>",
        p.free,
        if p.hardware.is_empty() {
            "Hardware"
        } else {
            "Optional paid hardware"
        },
        if p.hardware.is_empty() {
            "None required."
        } else {
            p.hardware
        }
    )
    .unwrap();
    let (label, lo, hi, v) = p.experiment;
    write!(s,"<section class='sheet'><h2>Predict the result</h2><p>{}</p><pre class='equation'>{}</pre><div class='try'><label for='experiment'>{label}</label><input id='experiment' type='range' min='{lo}' max='{hi}' value='{v}' style='{}'><output id='prediction' for='experiment'>{}</output></div></section><h2>Build and test</h2>",p.why,escape(p.equation),fill(i,v as f64),prediction(i,v as f64)).unwrap();
    for (j, step) in p.steps.iter().enumerate() {
        write!(
            s,
            "<details {}><summary><span>{:02}</span>{}</summary><div><p>{}</p>",
            if j == 0 { "open" } else { "" },
            j + 1,
            step.title,
            step.body
        )
        .unwrap();
        if !step.code.is_empty() {
            write!(s, "<pre><code>{}</code></pre>", escape(step.code)).unwrap();
        }
        write!(
            s,
            "<p class='expect'><b>Look for</b> · {}</p></div></details>",
            step.result
        )
        .unwrap();
    }
    write!(s,"<section class='sheet tips'><h2>Troubleshooting</h2><p>{}</p><h2>Challenge</h2><p>{}</p></section></div><div class='reference-col'><div class='sheet figure'><div class='blueprint'>{}</div><p>{}</p></div><section class='sheet checklist'><div class='row'><h2>Checklist</h2><span id='task-count' role='status'>{}</span></div>",p.fix,p.challenge,diagrams::draw(i),diagrams::CAPTIONS[i],progress.status(i)).unwrap();
    for (j, item) in p.checks.iter().enumerate() {
        write!(s,"<label><input type='checkbox' name='milestone' id='task{j}' {}><span>{item}</span></label>",if progress.checked(i,j){"checked"}else{""}).unwrap();
    }
    s+="<small>Saved locally · Separate from course credit</small></section><section class='sheet references'><h2>Revisit the textbook</h2>";
    for &j in p.lessons {
        let title = lesson_title(j);
        write!(s, "<a href='#learn{j}'>{:02} · {title}</a>", j + 1).unwrap();
    }
    s += "<h2>Free resources</h2>";
    for (title, url) in p.links {
        write!(
            s,
            "<a href='{url}' target='_blank' rel='noopener noreferrer'>{title} ↗</a>"
        )
        .unwrap();
    }
    s += "</section></div></div><div class='road-bottom'><a href='#roadmap'>← Project Roadmap</a>";
    if n < PROJECTS.len() {
        write!(
            s,
            "<a href='#project{}'>Next · {} →</a>",
            n + 1,
            PROJECTS[n].short
        )
        .unwrap();
    }
    s + "</div></div>"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_progress_survives_all_36_bits() {
        let mut p = Progress::default();
        assert_eq!(KEY, "projects.v1");
        assert_eq!(p.next(), Some(0));
        p.set(8, 3, true);
        assert_eq!(p.next(), Some(8));
        assert_eq!(p.bits(), 1 << 35);
        for i in 0..9 {
            for j in 0..CHECKS {
                p.set(i, j, true);
            }
            assert_eq!(p.mark(i), "✓");
        }
        assert_eq!(p.next(), None);
        let mut loaded = Progress::read(Some(&p.bits().to_string()));
        assert_eq!(loaded.bits(), (1 << 36) - 1);
        loaded.set(8, 3, false);
        assert_eq!(loaded.count(8), 3);
        assert_eq!(loaded.next(), Some(8));
        assert_eq!(loaded.count(0), 4);
        for bad in ["-1", "nan", "68719476736", "18446744073709551615"] {
            assert_eq!(Progress::read(Some(bad)).bits(), 0);
        }
    }
    #[test]
    fn levels_have_valid_links_and_steps() {
        let p = Progress::default();
        let map = overview(p);
        for (i, project) in PROJECTS.iter().enumerate() {
            assert!(map.contains(&format!("href='#project{}'", i + 1)));
            assert!(project.prior.iter().all(|n| (1..=i).contains(n)));
            assert!(project.lessons.len() >= 2 && project.lessons.iter().all(|n| *n < 32));
            assert!(
                project.links.len() >= 2
                    && project
                        .links
                        .iter()
                        .all(|(_, url)| url.starts_with("https://"))
            );
            assert!(project.steps.len() >= 3 && project.steps.iter().any(|s| !s.code.is_empty()));
            let page = guide(i, p, |_| "Example title");
            assert_eq!(page.matches("name='milestone'").count(), CHECKS);
            assert_eq!(page.matches("<summary>").count(), project.steps.len());
            assert!(!page.contains("<robot "));
            assert!(page.contains("<svg"));
        }
    }
    #[test]
    fn preview_values_match_examples() {
        for (i, expected) in [
            "1500 µs",
            "90°",
            "(1.000, 1.000)",
            "-90.0°",
            "30.0°/s",
            "0.100 m",
            "100.0 ms",
            "0.300 rad/s",
            "30 mm gap",
        ]
        .iter()
        .enumerate()
        {
            let (_, lo, hi, v) = PROJECTS[i].experiment;
            assert!(prediction(i, v as f64).contains(expected));
            assert_eq!(fill(i, lo as f64), "--fill:0%");
            assert_eq!(fill(i, hi as f64), "--fill:100%");
        }
        assert!(prediction(3, 200.).contains("unreachable"));
        assert!(prediction(8, 60.).contains("reject"));
    }
}
