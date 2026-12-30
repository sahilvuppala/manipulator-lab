mod transfer;
use crate::progress::{self, Backup};
use crate::{
    assessment::{self, Assessment, LESSON_MASK},
    certificate, course, roadmap,
};
use crate::{demos, icons::icon, lab::*, lessons::*, render::Render, scene::*, ui::*};
use glam::{DVec2 as V, Mat4, Vec2, Vec3 as P};
use std::{cell::RefCell, fmt::Write};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    Element, Event, HtmlInputElement as Input, HtmlSelectElement as Select, PointerEvent,
    WheelEvent,
};
fn win() -> web_sys::Window {
    web_sys::window().unwrap()
}
fn doc() -> web_sys::Document {
    win().document().unwrap()
}
fn find(id: &str) -> Option<Element> {
    doc().get_element_by_id(id)
}
fn el(id: &str) -> Element {
    find(id).unwrap()
}
fn html(id: &str, s: &str) {
    if let Some(e) = find(id) {
        e.set_inner_html(s)
    }
}
fn focus(selector: &str) {
    if let Ok(Some(e)) = doc().query_selector(selector) {
        let _ = e.unchecked_into::<web_sys::HtmlElement>().focus();
    }
}
fn popup() -> web_sys::HtmlDialogElement {
    el("popup").unchecked_into()
}
fn pressed(action: &str, name: &str, value: bool) {
    if let Ok(Some(btn)) = doc().query_selector(&format!("[data-act={action}]")) {
        let _ = btn.set_attribute(name, if value { "true" } else { "false" });
    }
}
fn save(k: &str, v: impl ToString) {
    if win()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| {
            s.set_item(&format!("manipulator-lab.v1.{k}"), &v.to_string())
                .ok()
        })
        .is_none()
    {
        html(
            "storage-warning",
            "Browser storage is unavailable. Changes may be lost on reload.",
        );
    }
}
fn stored(k: &str) -> Option<String> {
    win().local_storage().ok().flatten().and_then(|s| {
        s.get_item(&format!("manipulator-lab.v1.{k}"))
            .ok()
            .flatten()
    })
}
fn load(k: &str) -> u64 {
    stored(k)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_default()
        & LESSON_MASK
}
fn show_preview(visible: bool) {
    let _ = el("paper").toggle_attribute_with_force("hidden", !visible);
    for action in ["download", "print"] {
        if let Ok(Some(btn)) = doc().query_selector(&format!("[data-act={action}]")) {
            let _ = btn.toggle_attribute_with_force("disabled", !visible);
        }
    }
    html(
        "preview-status",
        if visible { "Preview ready below." } else { "" },
    );
    html("cert-error", "");
}
fn selected(id: &str, i: i32) {
    if let Some(e) = find(id) {
        e.unchecked_into::<Select>().set_selected_index(i)
    }
}
fn route() -> Page {
    let hash = win().location().hash().unwrap_or_default();
    let h = hash.trim_start_matches('#');
    if h == "roadmap" {
        Page::Roadmap(None)
    } else if let Some(i) =
        idx(h, "project", roadmap::PROJECTS.len() + 1).and_then(|n| n.checked_sub(1))
    {
        Page::Roadmap(Some(i))
    } else if h == "completion" {
        Page::Completion
    } else if h == "assessment" {
        Page::Assessment
    } else if h == "certificate" {
        Page::Certificate
    } else if let Some(i) = idx(h, "learn", LESSONS.len()) {
        Page::Learn(i)
    } else if let Some(i) = idx(h, "review", REVIEWS.len()) {
        Page::Review(i)
    } else {
        Page::Lab(idx(h, "lab", 4).unwrap_or(0))
    }
}
fn idx(a: &str, key: &str, n: usize) -> Option<usize> {
    a.strip_prefix(key)?.parse().ok().filter(|i| *i < n)
}
struct Browser {
    page: Page,
    l: Lab,
    c: Camera,
    renderer: Option<Render>,
    canvas: Option<Element>,
    tab: usize,
    matrix: Mat4,
    radius: f32,
    drag: Option<(i32, Vec2, u8)>,
    second: Option<(i32, Vec2)>,
    grab_offset: Vec2,
    location: Option<String>,
    incoming: Option<Backup>,
    saved: u64,
    done: u64,
    exam: Assessment,
    projects: roadmap::Progress,
    quiz: usize,
    last: f64,
    acc: f64,
    redraw: bool,
    pending: bool,
    expanded: bool,
}
thread_local! {static APP:RefCell<Browser>=RefCell::new(Browser{
 location:stored("last").filter(|s|progress::valid_location(s)),incoming:None,
 page:route(),l:Lab::default(),c:Camera::default(),renderer:None,canvas:None,tab:0,matrix:Mat4::IDENTITY,
 exam:stored("final.v1").and_then(|s|Assessment::decode(&s)).unwrap_or_default(),
 projects:roadmap::Progress::read(stored(roadmap::KEY).as_deref()),
 radius:1.,drag:None,second:None,grab_offset:Vec2::ZERO,saved:load("saved"),done:load("done"),quiz:0,last:0.,acc:0.,redraw:true,pending:false,expanded:false
});}
fn with(f: impl FnOnce(&mut Browser)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            f(&mut a);
            if !a.pending && (a.redraw || a.l.run) {
                a.pending = true;
                schedule();
            }
        }
    })
}
fn on(target: &web_sys::EventTarget, kind: &str, cb: impl FnMut(Event) + 'static) {
    let closure = Closure::<dyn FnMut(Event)>::new(cb);
    target
        .add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref())
        .unwrap();
    closure.forget();
}
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|p| {
        web_sys::console::error_1(&p.to_string().into())
    }));
    doc().body().unwrap().set_inner_html(&format!(
        "<style>{}</style><div id='root'></div><div id='storage-warning' role='status'></div><dialog id='popup' aria-labelledby='dialog-title'></dialog>",
        include_str!("style.css")
    ));
    transfer::listen();
    let frame = Closure::<dyn FnMut(f64)>::new(|now| with(|a| a.frame(now)));
    FRAME.with(|f| *f.borrow_mut() = Some(frame));
    with(|a| {
        if a.exam.eligible(a.done) && a.exam.date.is_empty() {
            a.save_exam();
        }
        a.mount()
    });
    on(&win(), "hashchange", |_| {
        with(|a| {
            a.page = route();
            a.mount();
            focus("h1");
        })
    });
    on(&win(), "resize", |_| {
        with(|a| {
            if doc().document_element().unwrap().client_width() > 1020 {
                a.menu(false);
            }
            a.redraw = true;
        })
    });
    // Opening a file picker synchronously dispatches another click on its input.
    let click = Closure::<dyn Fn(Event)>::new(|e: Event| {
        let Some(target) = e.target().and_then(|e| e.dyn_into::<Element>().ok()) else {
            return;
        };
        if let Ok(Some(btn)) = target.closest("[data-act]") {
            if let Some(k) = btn.get_attribute("data-act") {
                with(|a| a.click(&k))
            }
        }
    });
    doc()
        .add_event_listener_with_callback("click", click.as_ref().unchecked_ref())
        .unwrap();
    click.forget();
    for kind in ["input", "change"] {
        on(&doc(), kind, move |e| {
            let Some(t) = e.target().and_then(|e| e.dyn_into::<Element>().ok()) else {
                return;
            };
            if let Some(s) = t.dyn_ref::<Select>() {
                if kind != "change" {
                    return;
                }
                with(|a| match s.id().as_str() {
                    "camera" => a.camera(s.selected_index()),
                    "speed" => a.l.speed = s.value().parse().unwrap_or(1.),
                    _ => (),
                });
                return;
            }
            let Some(n) = t.dyn_ref::<Input>() else {
                return;
            };
            if n.name() == "milestone" {
                if kind == "change" {
                    with(|a| {
                        if let (Page::Roadmap(Some(i)), Some(j)) =
                            (a.page, idx(&n.id(), "task", roadmap::CHECKS))
                        {
                            a.projects.set(i, j, n.checked());
                            save(roadmap::KEY, a.projects.bits());
                            html("task-count", &a.projects.status(i));
                            html(&format!("level{i}"), &a.projects.mark(i));
                        }
                    });
                }
                return;
            }
            if n.id() == "experiment" {
                with(|a| {
                    if let Page::Roadmap(Some(i)) = a.page {
                        let v = n.value_as_number();
                        html("prediction", &roadmap::prediction(i, v));
                        let _ = n.set_attribute("style", &roadmap::fill(i, v));
                    }
                });
                return;
            }
            if n.id() == "learner" {
                if kind == "input" {
                    show_preview(false);
                }
                return;
            }
            if n.type_() == "radio" {
                if kind == "change" && n.checked() {
                    if let (Some(i), Ok(choice)) = (
                        idx(&n.name(), "final", assessment::COUNT),
                        n.value().parse(),
                    ) {
                        with(|a| {
                            a.exam.choose(i, choice);
                            a.save_exam();
                            html(
                                "answered",
                                &format!(
                                    "{} of {} answered",
                                    course::answered(&a.exam),
                                    assessment::COUNT
                                ),
                            );
                            html("missing", "");
                        });
                    }
                }
                return;
            }
            if !matches!(n.type_().as_str(), "range" | "number") {
                return;
            }
            let range = n.type_() == "range";
            if range && kind == "change" {
                return;
            }
            if !range && kind == "input" {
                if n.id().starts_with('n') {
                    with(|a| {
                        if a.l.run {
                            a.l.run = false;
                            a.update_play();
                        }
                    });
                }
                return;
            }
            let value = n.value_as_number();
            let id = n.id();
            if id.starts_with("answer") {
                return;
            }
            if id.len() < 2 {
                return;
            }
            with(|a| {
                let valid = value.is_finite()
                    && value >= n.min().parse().unwrap_or(-999.)
                    && value <= n.max().parse().unwrap_or(999.);
                let accepted = if valid {
                    a.change(&id[1..], value)
                } else {
                    a.l.status = format!(
                        "Enter a value from {} to {}. Previous value restored.",
                        n.min(),
                        n.max()
                    );
                    a.l.run = false;
                    false
                };
                a.refresh();
                if !accepted {
                    if let Some(msg) = find(&format!("error-{}", &id[1..])) {
                        msg.set_text_content(Some(&a.l.status));
                    }
                }
            })
        })
    }
    for typ in [
        "pointermove",
        "pointerup",
        "pointercancel",
        "lostpointercapture",
    ] {
        on(&doc(), typ, move |e| {
            with(|a| a.pointer(e.unchecked_into(), typ))
        })
    }
    on(&doc(), "keydown", |e| {
        let k = e.unchecked_into::<web_sys::KeyboardEvent>();
        if popup().open() {
            return;
        }
        if k.key() == "Escape" {
            with(|a| {
                if a.expanded {
                    a.expand(false);
                    focus("[data-act=expand]");
                } else if doc().body().unwrap().class_name() == "open" {
                    a.menu(false);
                    focus("[data-act=menu]");
                }
            })
        } else if !k.ctrl_key() && !k.meta_key() && !k.alt_key() {
            if let Some(e) = doc().active_element() {
                if e.id() == "canvas" {
                    with(|a| a.camera_key(&k));
                } else if k.key() == "Enter" {
                    if e.id() == "learner" {
                        with(|a| a.click("preview"));
                    }
                    if let Some(i) = idx(&e.id(), "answer", PRACTICE.len()) {
                        with(|a| a.click(&format!("check{i}")));
                    }
                }
            }
        }
    });
}
type FrameCallback = Closure<dyn FnMut(f64)>;
thread_local! {static FRAME: RefCell<Option<FrameCallback>> = const { RefCell::new(None) };}
fn schedule() {
    FRAME.with(|f| {
        let _ =
            win().request_animation_frame(f.borrow().as_ref().unwrap().as_ref().unchecked_ref());
    })
}
impl Browser {
    fn save_exam(&mut self) {
        if self.exam.eligible(self.done) && self.exam.date.is_empty() {
            let d = js_sys::Date::new_0();
            self.exam.record_completion(
                self.done,
                format!(
                    "{:04}-{:02}-{:02}",
                    d.get_full_year(),
                    d.get_month() + 1,
                    d.get_date()
                ),
            );
        }
        save("final.v1", self.exam.encode());
    }

    fn certificate_action(&self, k: &str) {
        if self.page != Page::Certificate || !self.exam.eligible(self.done) {
            return;
        }
        let paper = el("paper").unchecked_into::<web_sys::HtmlCanvasElement>();
        if k == "preview" {
            show_preview(false);
            let raw = el("learner").unchecked_into::<Input>().value();
            let Some(name) = assessment::learner_name(&raw) else {
                html("cert-error","Enter a name with at least one letter and up to 60 characters. Omit email addresses and angle brackets.");
                focus("#learner");
                return;
            };
            if certificate::draw(&paper, &name, &self.exam.date, self.exam.best.unwrap()).is_ok() {
                show_preview(true);
                paper.scroll_into_view();
            } else {
                html(
                    "cert-error",
                    "Preview unavailable. Enable 2D canvas in your browser and try again.",
                );
            }
        } else if !paper.has_attribute("hidden") {
            if k == "print" {
                let _ = win().print();
            } else if certificate::download(&paper).is_err() {
                html(
                    "cert-error",
                    "Download unavailable. Choose Print and save as PDF.",
                );
            }
        }
    }
    fn lesson(&self) -> Option<usize> {
        if let Page::Learn(i) = self.page {
            Some(i)
        } else {
            None
        }
    }
    fn mount(&mut self) {
        self.l.enter(self.page);
        self.tab = 0;
        self.drag = None;
        self.second = None;
        self.c = Camera::default();
        self.expanded = false;
        self.acc = 0.;
        self.redraw = true;
        self.menu(false);
        let visit = match self.page {
            Page::Learn(i) => Some(format!("learn{i}")),
            Page::Roadmap(Some(i)) => Some(format!("project{}", i + 1)),
            _ => None,
        };
        if let Some(route) = visit {
            save("last", &route);
            self.location = Some(route);
        }
        self.incoming = None;
        let mut s = nav(
            self.page,
            self.done,
            self.saved,
            self.projects,
            self.location.is_some(),
        );
        s += "<main>";
        match self.page {
            Page::Lab(m) => {
                write!(s,"<div class='heading'><div><div class='eyebrow'><span></span>2R Planar Arm <i>·</i> 2 DOF</div><h1>{}</h1></div><div class='actions'>{}{}</div></div>",MODES[m],button("reset","reset","Reset","outline"),button(&format!("learn{}",TOPIC[m]),"book","View lesson","primary")).unwrap();
                s += &self.sandbox(true);
            }
            Page::Learn(i) => {
                s += &intro(i, self.saved, self.done);
                s += &self.sandbox(i == 0 || i >= 18);
                s += &lesson_end(i, self.done);
            }
            Page::Review(i) => s += &revision(i, self.saved, self.done, self.quiz),
            Page::Roadmap(None) => s += &roadmap::overview(self.projects),
            Page::Roadmap(Some(i)) => s += &roadmap::guide(i, self.projects, |j| LESSONS[j].title),
            Page::Completion => s += &course::completion(self.done, &self.exam),
            Page::Assessment => s += &course::assessment(self.done, &self.exam),
            Page::Certificate => s += &course::certificate(self.done, &self.exam),
        }
        s += "</main>";
        popup().close();
        html("root", &s);
        if let Ok(Some(e)) = doc().query_selector("h1") {
            let _ = e.set_attribute("tabindex", "-1");
        }
        pressed("menu", "aria-expanded", false);
        pressed("fold", "aria-expanded", true);
        pressed("expand", "aria-pressed", false);
        win().scroll_to_with_x_and_y(0., 0.);
        if let Ok(Some(item)) = doc().query_selector("aside .active") {
            let y = item.unchecked_into::<web_sys::HtmlElement>().offset_top();
            el("side-anchor").set_scroll_top((y - 230).max(0));
        }
        if let Some(canvas) = find("canvas") {
            // Retain one context, including its GPU buffers and event handlers, across routes.
            if let Some(old) = &self.canvas {
                canvas
                    .parent_node()
                    .unwrap()
                    .replace_child(old, &canvas)
                    .unwrap();
                self.sync();
                self.refresh();
                return;
            }
            self.canvas = Some(canvas.clone());
            self.renderer = Render::new(canvas.clone().unchecked_into())
                .map_err(|e| web_sys::console::warn_1(&e))
                .ok();
            on(&canvas, "pointerdown", |e| {
                with(|a| a.pointer(e.unchecked_into(), "pointerdown"))
            });
            on(&canvas, "contextmenu", |e| e.prevent_default());
            on(&canvas, "wheel", |e| {
                if e.unchecked_ref::<WheelEvent>().ctrl_key() {
                    return;
                }
                e.prevent_default();
                let w: WheelEvent = e.unchecked_into();
                with(|a| a.zoom((-w.delta_y() as f32 * 0.001).exp()))
            });
            on(&canvas, "webglcontextlost", |e| {
                e.prevent_default();
                with(|a| {
                    a.renderer = None;
                    a.l.run = false;
                    if find("canvas").is_some() {
                        a.refresh()
                    }
                })
            });
            on(&canvas, "webglcontextrestored", |_| {
                with(|a| {
                    a.renderer = a
                        .canvas
                        .clone()
                        .and_then(|c| Render::new(c.unchecked_into()).ok());
                    if find("canvas").is_some() {
                        a.refresh()
                    }
                })
            });
            self.sync();
            self.refresh();
        }
    }
    fn sandbox(&self, play: bool) -> String {
        let mut s=format!("<div class='work'>{}<section class='controls card'><div class='panelhead'>{}Parameters</div><div id='inputs'></div></section></div>",viewport(play),icon("sliders"));
        if let Some(i) = self.lesson() {
            s+=&format!("<section class='card math'><h3>{}</h3><div class='equation'>{}</div><div id='live'></div></section>",LESSONS[i].math_title,LESSONS[i].math);
        }
        if self.lesson().is_none_or(|i| i >= 18 || i == 0) {
            s += "<section class='card lower'><div class='row'><div class='tabs' id='tabs'></div>";
            s += &small("fold", "down", "Toggle results");
            s += "</div><div id='results'></div></section>";
        }
        s
    }
    fn sync(&self) {
        let pos = find("inputs").map_or(0, |e| e.scroll_top());
        let open = find("limits").is_some_and(|e| e.has_attribute("open"));
        html("inputs", &controls(&self.l, self.lesson()));
        if open {
            if let Some(e) = find("limits") {
                let _ = e.set_attribute("open", "");
            }
        }
        if let Some(e) = find("inputs") {
            e.set_scroll_top(pos)
        }
        html("switches", &switches(&self.l));
        html("tabs", &tabs(self.l.mode, self.tab));
    }
    fn update_play(&self) {
        if let Ok(Some(btn)) = doc().query_selector("[data-act=play]") {
            let running = self.l.run;
            let name = if running { "Pause" } else { "Play" };
            if btn.get_attribute("title").as_deref() != Some(name) {
                btn.set_inner_html(&icon(if running { "pause" } else { "play" }));
                let _ = btn.set_attribute("title", name);
                let _ = btn.set_attribute("aria-label", name);
            }
        }
    }
    fn refresh(&mut self) {
        let l = &self.l;
        if find("results").is_some_and(|e| !e.has_attribute("hidden")) {
            html("results", &data(l, self.tab))
        }
        if let Some(i) = self.lesson() {
            html("live", &live(i, l))
        }
        if l.mode == 1 {
            let active = doc()
                .active_element()
                .and_then(|e| e.get_attribute("data-act"));
            html("branches", &branches(l));
            if let Some(id) = active.filter(|s| s.starts_with("branch")) {
                focus(&format!("[data-act={id}]"));
            }
        }
        html("clock", &format!("{:.2} s", l.t));
        self.update_play();
        let status = if !l.status.is_empty() {
            &l.status
        } else if self.lesson().is_none_or(|i| i == 0 || i >= 18) && l.motion.q.y.sin().abs() < 0.04
        {
            if l.motion.q.y.sin().abs() < 1e-7 {
                "Singular pose · det J = 0"
            } else {
                "Near singularity · small |det J|"
            }
        } else {
            ""
        };
        let fallback = if self.renderer.is_none() {
            "3D requires WebGL 2. Numerical controls remain available. "
        } else {
            ""
        };
        let notice = el("notice");
        let message = format!("{fallback}{status}");
        if notice.text_content().as_deref() != Some(&message) {
            notice.set_text_content(Some(&message));
        }
        if let Ok(Some(error)) = doc().query_selector(".error:not(:empty)") {
            error.set_text_content(None);
        }
        if l.run {
            // During playback only angles, rates and the IK target can change.
            for i in 0..2 {
                self.update(&format!("q{i}"), l.motion.q[i].to_degrees());
                self.update(&format!("v{i}"), l.motion.v[i]);
                self.update(&format!("p{i}"), l.target[i]);
            }
        } else {
            self.update_values();
        }
        self.redraw = true;
    }
    fn update_values(&self) {
        let l = &self.l;
        for (s, v) in [
            ("q", l.motion.q * 180. / std::f64::consts::PI),
            ("p", l.target),
            ("v", l.motion.v),
            ("a", l.desired),
            ("t", l.applied),
            ("l", l.arm.l),
            ("c", l.arm.com),
            ("i", l.arm.inertia),
            ("m", l.arm.mass),
            ("tw", l.twist * 180. / std::f64::consts::PI),
            ("d", l.dh_d),
            ("lo", l.arm.lo * 180. / std::f64::consts::PI),
            ("hi", l.arm.hi * 180. / std::f64::consts::PI),
        ] {
            for j in 0..2 {
                self.update(&format!("{s}{j}"), v[j])
            }
        }
        self.update("g", l.arm.gravity);
        self.update("load", l.arm.payload);
        if let Some(ix @ 1..=13) = self.lesson() {
            for (i, v) in demos::physical(ix, l).into_iter().enumerate() {
                self.update(&format!("demo{i}"), v as f64)
            }
        }
    }
    fn update(&self, id: &str, v: f64) {
        let Some(n) = find(&format!("n{id}")) else {
            return;
        };
        let r = el(&format!("r{id}")).unchecked_into::<Input>();
        let input = n.unchecked_ref::<Input>();
        let arm = self.l.arm;
        let i = usize::from(id.ends_with('1'));
        let bounds = match id {
            "q0" | "q1" => Some((arm.lo[i].to_degrees(), arm.hi[i].to_degrees())),
            "c0" | "c1" => Some((0., arm.l[i])),
            _ => None,
        };
        if let Some((lo, hi)) = bounds {
            for field in [input, &r] {
                if field.min() != lo.to_string() {
                    field.set_min(&lo.to_string());
                }
                if field.max() != hi.to_string() {
                    field.set_max(&hi.to_string());
                }
            }
        }
        let display = format!("{v:.3}");
        let value = display.trim_end_matches('0').trim_end_matches('.');
        if input.value() != value {
            input.set_value(value);
        }
        let min = r.min().parse::<f64>().unwrap();
        let max = r.max().parse::<f64>().unwrap();
        r.set_value_as_number(v);
        let _ = r.set_attribute(
            "style",
            &format!("--fill:{}%", 100. * (v - min) / (max - min)),
        );
    }
    fn change(&mut self, id: &str, v: f64) -> bool {
        let lesson = self.lesson().unwrap_or(0);
        let l = &mut self.l;
        let a = l.arm;
        let previous = l.motion;
        let i = usize::from(id.ends_with('1'));
        let rad = v.to_radians();
        match id.trim_end_matches(|c: char| c.is_numeric()) {
            "q" => l.motion.q[i] = rad,
            "p" => l.target[i] = v,
            "v" => l.motion.v[i] = v,
            "t" => l.applied[i] = v,
            "a" => l.desired[i] = v,
            "m" => l.arm.mass[i] = v,
            "c" => l.arm.com[i] = v,
            "i" => l.arm.inertia[i] = v,
            "l" => {
                l.arm.com[i] = a.com[i] / a.l[i] * v;
                l.arm.l[i] = v
            }
            "lo" => l.arm.lo[i] = rad,
            "hi" => l.arm.hi[i] = rad,
            "g" => l.arm.gravity = v,
            "load" => l.arm.payload = v,
            "tw" => l.twist[i] = rad,
            "d" => l.dh_d[i] = v,
            "demo" => {
                let j = id[4..].parse::<usize>().unwrap();
                let (origin, range, _) = demos::dimensions(lesson)[j];
                l.demo[j] = (v - origin) / range
            }
            _ => (),
        }
        if let Err(e) = l.arm.validate() {
            l.run = false;
            l.status = e.into();
            l.arm = a;
            l.motion = previous;
            return false;
        }
        l.reset_time();
        if !l.arm.permits(l.motion.q) {
            l.motion.q = l.motion.q.clamp(l.arm.lo, l.arm.hi);
            l.status = "Pose moved to the new joint limit.".into()
        }
        if l.mode == 1 {
            l.solve();
        }
        if l.mode < 2 {
            l.motion.v = V::ZERO;
            l.desired = V::ZERO;
        }
        l.start = l.motion;
        true
    }
    fn menu(&self, b: bool) {
        doc()
            .body()
            .unwrap()
            .set_class_name(if b { "open" } else { "" });
        pressed("menu", "aria-expanded", b);
        if let Ok(Some(main)) = doc().query_selector("main") {
            let _ = main.toggle_attribute_with_force("inert", b);
        }
        if b {
            focus("aside .active");
        }
    }
    fn expand(&mut self, b: bool) {
        self.expanded = b;
        pressed("expand", "aria-pressed", b);
        if let Ok(Some(e)) = doc().query_selector(".stage") {
            e.set_class_name(if b {
                "stage card expanded"
            } else {
                "stage card"
            })
        }
        if b {
            focus("#canvas");
        }
        self.redraw = true
    }
    fn camera(&mut self, i: i32) {
        self.c = Camera::default();
        if i != 0 {
            self.c.front = true;
            self.c.pitch = if i == 3 { 1.57 } else { 0. };
            self.c.yaw = if i == 2 { 1.57 } else { 0. };
        }
        selected("camera", i);
        self.redraw = true;
    }
    fn zoom(&mut self, f: f32) {
        self.c.zoom = (self.c.zoom * f).clamp(0.25, 4.);
        self.redraw = true
    }
    fn orbit(&mut self, diff: Vec2) {
        self.c.yaw -= diff.x * 0.009;
        self.c.pitch = (self.c.pitch + diff.y * 0.008).clamp(-1.54, 1.54);
        self.c.front = false;
        selected("camera", 0);
        self.redraw = true;
    }
    fn pan(&mut self, diff: Vec2, h: f32) {
        self.c.pan +=
            self.c.rotation() * P::new(-diff.x, diff.y, 0.) * (2. * self.radius / self.c.zoom / h);
        self.redraw = true;
    }
    fn camera_key(&mut self, key: &web_sys::KeyboardEvent) {
        let dir = match key.key().as_str() {
            "ArrowLeft" => -Vec2::X,
            "ArrowRight" => Vec2::X,
            "ArrowUp" => -Vec2::Y,
            "ArrowDown" => Vec2::Y,
            "+" | "=" => {
                self.zoom(1.2);
                Vec2::ZERO
            }
            "-" => {
                self.zoom(1. / 1.2);
                Vec2::ZERO
            }
            "Home" => {
                self.camera(0);
                Vec2::ZERO
            }
            _ => return,
        };
        key.prevent_default();
        if dir != Vec2::ZERO {
            if key.shift_key() {
                self.pan(dir * 24., el("canvas").client_height() as f32)
            } else {
                self.orbit(dir * 16.)
            }
        }
    }
    fn go(&mut self, id: &str) {
        self.menu(false);
        popup().close();
        let _ = win().location().set_hash(id);
    }
    fn click(&mut self, k: &str) {
        if let Some(i) = idx(k, "check", PRACTICE.len()) {
            let (_, _, unit, answer, solution) = PRACTICE[i];
            let value = el(&format!("answer{i}"))
                .unchecked_into::<Input>()
                .value_as_number();
            let reply = if !value.is_finite() {
                "<p>Enter a number first.</p>".into()
            } else if (value - answer).abs() <= 0.005001 {
                format!("<p><b class='mint'>Correct.</b> {solution} ≈ {answer:.2} {unit}</p>")
            } else {
                format!("<p><b class='gold'>Try again.</b> Check the units and signs.</p><details><summary>Show solution</summary><p>{solution} ≈ {answer:.2} {unit}</p></details>")
            };
            html(&format!("response{i}"), &reply);
            return;
        }
        if matches!(k, "completion" | "assessment" | "certificate" | "roadmap")
            || k.starts_with("project")
            || ["lab", "review", "learn"].iter().any(|p| k.starts_with(p))
        {
            self.go(k);
            return;
        }
        if let Some(i) = idx(k, "switch", 4) {
            self.l.show[i] ^= true;
            pressed(k, "aria-checked", self.l.show[i]);
            self.redraw = true;
            return;
        }
        if let Some(i) = idx(k, "tab", 5) {
            self.tab = i;
            html("tabs", &tabs(self.l.mode, i));
            focus(&format!("[data-act={k}]"));
            let _ = el("results").remove_attribute("hidden");
            pressed("fold", "aria-expanded", true);
            html("results", &data(&self.l, i));
            return;
        }
        if let Some(i) = idx(k, "branch", 2) {
            self.l.reset_time();
            self.l.branch = i;
            self.l.solve();
            self.l.start = self.l.motion;
            self.refresh();
            return;
        }
        if let Some(i) = idx(k, "ans", 3) {
            let ix = self.lesson().unwrap_or(self.quiz);
            let ok = LESSONS[ix].correct == i;
            if ok {
                self.done |= 1 << ix;
                save("done", self.done);
                if self.exam.eligible(self.done) && self.exam.date.is_empty() {
                    self.save_exam();
                }
                if let Ok(Some(mark)) =
                    doc().query_selector(&format!("aside [data-act=learn{ix}] .num"))
                {
                    mark.set_text_content(Some("✓"));
                }
                html(
                    "progress-count",
                    &format!("{} / {}", self.done.count_ones(), LESSONS.len()),
                );
                let _ = el("progress-bar").set_attribute(
                    "style",
                    &format!(
                        "width:{}%",
                        100 * self.done.count_ones() as usize / LESSONS.len()
                    ),
                );
            }
            let next = if ok && self.done == LESSON_MASK {
                " All lessons complete. <a href='#completion'>View Course Completion</a>"
            } else {
                ""
            };
            html(
                "feedback",
                &format!(
                    "<p class='{}'>{} {}{next}</p>",
                    if ok { "mint" } else { "gold" },
                    if ok { "Correct." } else { "Try again." },
                    LESSONS[ix].why
                ),
            );
            return;
        }
        match k {
            "submit" if self.page == Page::Assessment => {
                if let Err(i) = self.exam.submit() {
                    html(
                        "missing",
                        &format!("Answer question {} before submitting.", i + 1),
                    );
                    focus(&format!("[name=final{i}]"));
                    return;
                }
                self.save_exam();
                self.mount();
                focus("h1");
                return;
            }
            "retake" if self.page == Page::Assessment => {
                self.exam.retake();
                self.save_exam();
                self.mount();
                focus("h1");
                return;
            }
            "preview" | "download" | "print" => {
                self.certificate_action(k);
                return;
            }
            "last-session" => {
                if let Some(route) = self.location.clone() {
                    self.go(&route)
                }
                return;
            }
            "export" | "import" | "replace" if self.page == Page::Completion => {
                self.transfer(k);
                return;
            }
            "resume" => {
                if self.done == LESSON_MASK {
                    self.go("completion");
                    return;
                }
                self.go(&format!(
                    "learn{}",
                    (0..LESSONS.len())
                        .find(|i| self.done >> i & 1 == 0)
                        .unwrap_or(0)
                ));
                return;
            }
            "menu" => {
                self.menu(doc().body().unwrap().class_name() != "open");
                return;
            }
            "close" => {
                popup().close();
                return;
            }
            "help" => {
                html("popup", &guide());
                let _ = popup().show_modal();
                return;
            }
            "bookmark" => {
                if let Some(i) = self.lesson() {
                    self.saved ^= 1 << i;
                    save("saved", self.saved);
                    html("bookmark", &bookmark(i, self.saved));
                    let label = format!("Bookmarks ({})", self.saved.count_ones());
                    if let Ok(Some(b)) = doc().query_selector(".tools [data-act=review5]") {
                        let _ = b.set_attribute("title", &label);
                        let _ = b.set_attribute("aria-label", &label);
                    }
                    focus("#bookmark button");
                }
                return;
            }
            "clear" => {
                html("popup", &confirm_clear());
                let _ = popup().show_modal();
                return;
            }
            "confirmed" => {
                if self
                    .location
                    .as_deref()
                    .is_some_and(|r| r.starts_with("learn"))
                {
                    self.location = None;
                    save("last", "");
                }
                self.saved = 0;
                self.done = 0;
                self.exam = Assessment::default();
                self.save_exam();
                save("saved", 0);
                save("done", 0);
                self.mount();
                return;
            }
            "nextquiz" => {
                self.quiz = (self.quiz + 1) % LESSONS.len();
                self.mount();
                return;
            }
            "fold" => {
                let e = el("results");
                if e.has_attribute("hidden") {
                    let _ = e.remove_attribute("hidden");
                    html("results", &data(&self.l, self.tab));
                } else {
                    let _ = e.set_attribute("hidden", "");
                }
                pressed("fold", "aria-expanded", !e.has_attribute("hidden"));
                return;
            }
            "expand" => {
                self.expand(!self.expanded);
                return;
            }
            "fit" => {
                self.camera(0);
                if self.l.mode == 1 {
                    let reach = self.l.arm.l.element_sum();
                    self.c.zoom = (reach / self.l.target.length()).clamp(0.25, 1.) as f32;
                }
                return;
            }
            "plus" => {
                self.zoom(1.2);
                return;
            }
            "minus" => {
                self.zoom(1. / 1.2);
                return;
            }
            "reset" => {
                self.l = Lab::default();
                self.mount();
                return;
            }
            "play" => {
                self.l.run ^= true;
                self.last = 0.;
                self.acc = 0.;
                self.l.status.clear()
            }
            "rewind" => {
                self.l.motion = self.l.start;
                self.l.reset_time();
                if self.l.mode != 3 {
                    self.l.desired = V::ZERO;
                }
                self.l.target = self.l.arm.fk(self.l.motion.q);
                self.l.branch = (self.l.motion.q.y > 0.) as usize
            }
            "step" => {
                self.l.run = false;
                self.l.tick(8)
            }
            "required" | "drive" => {
                self.l.reset_time();
                self.l.drive = k == "drive";
                self.sync();
                focus(&format!("[data-act={k}]"));
            }
            "compensate" => {
                self.l.motion.v = V::ZERO;
                self.l.reset_time();
                self.l.applied = self.l.arm.terms(self.l.motion).gravity;
                self.sync();
                focus("[data-act=compensate]");
            }
            _ => return,
        }
        self.refresh();
    }
    fn frame(&mut self, now: f64) {
        self.pending = false;
        if self.l.run {
            if self.last > 0. {
                self.acc += ((now - self.last) / 1000.).min(0.1) * self.l.speed
            }
            self.last = now;
            if self.acc >= crate::robot::DT * 4. {
                let steps = (self.acc / crate::robot::DT) as usize;
                self.acc -= steps as f64 * crate::robot::DT;
                self.l.tick(steps);
                self.refresh();
            }
        }
        if self.redraw {
            self.redraw = false;
            self.paint()
        }
    }
    fn paint(&mut self) {
        let Some(renderer) = &self.renderer else {
            return;
        };
        let Some(canvas) = find("canvas") else { return };
        let (w, h) = (canvas.client_width() as f32, canvas.client_height() as f32);
        if w < 1. || h < 1. {
            return;
        }
        let aspect = w / h;
        let mut scene = Scene::default();
        let l = &self.l;
        let q = l.motion.q;
        let mut center = P::new(0.78, 0.41, 0.);
        let mut r = 0.89_f32.max(1.32 / aspect);
        let mut floor = -0.271;
        if let Some(i @ 1..=17) = self.lesson() {
            demos::scene(&mut scene, i, l);
            center = P::new(0., 0.57, 0.);
            r = 1.05_f32.max(1.5 / aspect);
            if i >= 14 {
                center = P::new(0.65, 0.35, 0.);
                r = 1.62_f32.max(2.1 / aspect);
                for m in l.matrices().into_iter().step_by(2) {
                    let d = self.c.rotation().inverse() * (m.w_axis.truncate().as_vec3() - center);
                    r = r.max((d.y.abs() + 0.5).max((d.x.abs() + 0.5) / aspect) + 0.19 * d.z);
                }
            }
        } else {
            scene.arm(l.arm, q, l.show);
            let tip = l.arm.fk(q).as_vec2().extend(0.);
            let elbow = (crate::robot::unit(q.x) * l.arm.l.x).as_vec2().extend(0.);
            floor *= (l.arm.l.min_element() as f32 * 1.1).min(1.);
            if l.mode == 2 {
                let j = l.arm.jac(q);
                for (v, c) in [(j.x_axis, BLUE), (j.y_axis, AMBER)] {
                    scene.arrow(tip, v.as_vec2().extend(0.) * 0.24, c)
                }
                let vel = j * l.motion.v;
                if vel.length() > 1e-4 {
                    scene.arrow(tip, vel.as_vec2().extend(0.) * 0.18, MINT)
                }
            }
            if l.mode == 3 {
                for (j, p) in [P::ZERO, elbow].into_iter().enumerate() {
                    let pos = p
                        + (if j == 0 { elbow } else { tip - elbow })
                            * (l.arm.com[j] / l.arm.l[j]) as f32
                        + P::Z * 0.16;
                    scene.ball(pos, 0.032, 0xffed91);
                    scene.arrow(
                        pos,
                        -P::Y * (l.arm.mass[j] * l.arm.gravity * 0.011) as f32,
                        0xffce5e,
                    );
                }
                if l.arm.payload > 0. {
                    scene.ball(tip, 0.055 * (l.arm.payload as f32).cbrt(), MINT);
                    scene.arrow(
                        tip,
                        -P::Y * (l.arm.payload * l.arm.gravity * 0.011) as f32,
                        0xffce5e,
                    )
                }
            }
            if l.show[3] {
                scene.workspace(l.arm)
            }
            if l.show[3] || l.mode == 1 {
                center = P::ZERO;
                r = (l.arm.l.x + l.arm.l.y) as f32 * 1.16 / aspect.min(1.)
            } else {
                let lo = elbow.min(tip).min(P::ZERO) - P::new(0.32, 0.33, 0.);
                let hi = elbow.max(tip).max(P::ZERO) + P::new(0.35, 0.27, 0.);
                let span = hi - lo;
                r = r.max(span.y * 0.54).max(span.x * 0.56 / aspect);
                let margin = P::new(r * aspect, r, 0.) * 0.91;
                center = center.max(hi - margin).min(lo + margin);
            }
        }
        self.radius = r;
        if !self.c.front || self.c.pitch.abs() > 0.05 {
            scene.grid(floor)
        }
        let m = self.c.matrix(center, r, aspect);
        self.matrix = m;
        renderer.paint(&scene, m, self.c.rotation() * P::Z, w, h);
        let mut s = String::new();
        let mut occupied = Vec::<(f32, f32, f32)>::new();
        for Label(p, t, c, dx, dy) in scene.labels {
            let compact = l.mode == 1 || l.show[3];
            if compact && (t == "End effector" || (w < 530. && t.starts_with('L'))) {
                continue;
            }
            let ndc = m.project_point3(p);
            let x = (ndc.x + 1.) * w / 2.;
            let y = (1. - ndc.y) * h / 2.;
            if x < 0. || x > w || y < 0. || y > h {
                continue;
            }
            let half = t.chars().count() as f32 * 3.5 + 10.;
            let (dx, dy) = if compact && t.starts_with('L') {
                let link = if t == "L₁" {
                    crate::robot::unit(q.x)
                } else {
                    crate::robot::unit(q.x + q.y)
                };
                let line = m.project_point3(p + link.as_vec2().extend(0.) * 0.1) - ndc;
                let n = Vec2::new(line.y * h, line.x * w).normalize_or_zero() * 35.;
                (n.x, n.y)
            } else if t == "J2" && !compact && w > 520. {
                (74., -37.)
            } else {
                (dx as f32, dy as f32)
            };
            let Some((tx, ty)) = [
                (dx, dy),
                (-dx, -dy),
                (dx, -dy),
                (-dx, dy),
                (0., 46.),
                (0., -46.),
            ]
            .into_iter()
            .map(|(a, b)| (x + a, y + b))
            .find(|&(a, b)| {
                a > half
                    && a < w - half
                    && b > 15.
                    && b < h - 16.
                    && !occupied
                        .iter()
                        .any(|&(ox, oy, r)| (ox - a).abs() < r + half && (oy - b).abs() < 26.)
            }) else {
                continue;
            };
            occupied.push((tx, ty, half));
            let rad = (tx - x).hypot(ty - y);
            let angle = (ty - y).atan2(tx - x);
            write!(s,"<div class='leader' style='left:{x}px;top:{y}px;width:{rad}px;transform:rotate({angle}rad);color:#{c:06x}'></div><span class='tag' style='left:{tx}px;top:{ty}px;color:#{c:06x}'>{t}</span>").unwrap()
        }
        if l.mode == 1 {
            let p = m.project_point3(l.target.as_vec2().extend(0.));
            write!(
                s,
                "<span class='target' style='left:{}%;top:{}%'>{}</span>",
                (1. + p.x) * 50.,
                (1. - p.y) * 50.,
                icon("ik")
            )
            .unwrap();
        }
        s += "<svg class='triad' viewBox='-45 -45 90 90'>";
        for (axis, k, c) in [
            (P::X, "X", "#ff6477"),
            (P::Y, "Y", "#4ad793"),
            (P::Z, "Z", "#609dff"),
        ] {
            let a = self.c.rotation().inverse() * axis;
            write!(s,"<path d='M0 0L{} {}' stroke='{c}' stroke-width='2'/><circle cx='{}' cy='{}' r='3' fill='{c}'/><text x='{}' y='{}' fill='{c}'>{k}</text>",a.x*27.,-a.y*27.,a.x*27.,-a.y*27.,a.x*39.,-a.y*39.+4.).unwrap();
        }
        s += "</svg>";
        html("overlay", &s);
    }
    fn pointer(&mut self, e: PointerEvent, ty: &str) {
        if self.renderer.is_none() || (ty != "pointerdown" && self.drag.is_none()) {
            return;
        }
        let p = Vec2::new(e.client_x() as f32, e.client_y() as f32);
        let Some(canvas) = find("canvas") else { return };
        let rect = canvas.get_bounding_client_rect();
        let h = rect.height() as f32;
        let w = rect.width() as f32;
        let mut point = p - Vec2::new(rect.left() as f32, rect.top() as f32);
        if ty == "pointerdown" {
            if self.second.is_some() {
                return;
            }
            let _ = canvas.set_pointer_capture(e.pointer_id());
            if self.drag.is_some() {
                self.second = Some((e.pointer_id(), p));
                return;
            }
            let hit = self
                .matrix
                .project_point3(self.l.target.as_vec2().extend(0.));
            let target = Vec2::new((1. + hit.x) * w / 2., (1. - hit.y) * h / 2.);
            let mode = if e.shift_key() || e.button() != 0 {
                1
            } else if self.l.mode == 1 && (point.distance(target) < 32. || e.alt_key()) {
                self.grab_offset = if e.alt_key() {
                    Vec2::ZERO
                } else {
                    target - point
                };
                2
            } else {
                0
            };
            self.drag = Some((e.pointer_id(), p, mode));
            return;
        }
        let Some((id, prev, mode)) = self.drag else {
            return;
        };
        if let Some((other, pos)) = self.second {
            let fixed = if e.pointer_id() == id {
                pos
            } else if e.pointer_id() == other {
                prev
            } else {
                return;
            };
            if ty != "pointermove" {
                // End both contacts so lifting a finger cannot move the IK target.
                self.second = None;
                self.drag = None;
                return;
            }
            let old = if e.pointer_id() == id {
                self.drag = Some((id, p, mode));
                prev
            } else {
                self.second = Some((other, p));
                pos
            };
            self.pan((p - old) * 0.5, h);
            self.zoom(p.distance(fixed).max(12.) / old.distance(fixed).max(12.));
            return;
        }
        if id != e.pointer_id() {
            return;
        }
        if ty != "pointermove" {
            self.drag = None;
            return;
        }
        self.drag = Some((id, p, mode));
        let diff = p - prev;
        match mode {
            1 => self.pan(diff, h),
            2 => {
                point += self.grab_offset;
                let inv = self.matrix.inverse();
                let a =
                    inv.project_point3(P::new(point.x * 2. / w - 1., 1. - point.y * 2. / h, -1.));
                let b =
                    inv.project_point3(P::new(point.x * 2. / w - 1., 1. - point.y * 2. / h, 1.));
                let d = b - a;
                if d.z.abs() < d.length() * 0.04 {
                    self.l.status = "Choose Front or Perspective to drag in the XY plane.".into()
                } else {
                    self.l.reset_time();
                    self.l.target = (a - d * (a.z / d.z))
                        .truncate()
                        .as_dvec2()
                        .clamp(V::splat(-4.), V::splat(4.));
                    self.l.solve();
                    self.l.start = self.l.motion;
                }
                self.refresh()
            }
            _ => self.orbit(diff),
        }
        self.redraw = true;
    }
}
