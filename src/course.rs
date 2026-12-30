use crate::{assessment::*, lessons::LESSONS, ui::button};
use std::fmt::Write;

pub const TITLE: &str = "Robotic Manipulators: Kinematics and Dynamics";
pub const URL: &str = "https://sahilvuppala.github.io/manipulator-lab/";
pub const VERSION: &str = "V1.4";
pub const NOTICE:&str="Independently issued by Manipulator Lab · Non-accredited · Based on browser-local completion data";

fn heading(title: &str) -> String {
    format!("<div class='eyebrow'><span></span>Manipulator Lab · {VERSION}</div><h1>{title}</h1>")
}

pub fn completion(done: u64, exam: &Assessment) -> String {
    let n = done.count_ones() as usize;
    let total = LESSONS.len();
    let left = total - n;
    let pct = (100 * n + total / 2) / total;
    let mut s = heading("Course Completion");
    write!(s,"<section class='card article overview'><div class='row'><h2>Lesson progress</h2><b class='blue'>{pct}%</b></div>
        <progress value='{n}' max='{total}' aria-label='Lessons completed'></progress>
        <div class='row'><b>{n} of {total} completed</b><span>{left} remaining</span></div>
        <p>Answer the check in each lesson correctly to complete it. Your final assessment is scored separately.</p></section>").unwrap();
    let (status, action) = match exam.best {
        Some(score) if exam.submitted => (
            format!(
                "Best score {score}% · {}",
                if score >= PASS { "Passed" } else { "Try again" }
            ),
            "Review results",
        ),
        best => (
            format!(
                "{} of {COUNT} answered{}",
                answered(exam),
                best.map(|b| format!(" · Best score {b}%"))
                    .unwrap_or_default()
            ),
            if answered(exam) > 0 {
                "Resume assessment"
            } else {
                "Start assessment"
            },
        ),
    };
    let (lock, explanation) = if exam.eligible(done) {
        (
            "Unlocked",
            "Enter your name to preview, print or download your certificate.",
        )
    } else {
        (
            "Locked",
            "Complete all 32 lessons and pass the final assessment to unlock your certificate.",
        )
    };
    write!(s,"<div class='milestones'><section class='card article'><h2>Final assessment</h2><b class='blue'>{status}</b>
        <p>{COUNT} questions · {PASS}% to pass. Retake as often as you like. Your highest score counts.</p>{}</section>
        <section class='card article'><h2>Certificate of Completion</h2><b class='{}'>{lock}</b><p>{explanation}</p>{}</section></div>",
        button("assessment","check",action,"primary"),if exam.eligible(done){"mint"}else{"gold"}, if exam.eligible(done){button("certificate","cap","Open certificate","primary")}else{String::new()}).unwrap();
    write!(s,"<section class='card article'><h2>Progress backup</h2><p>Save a JSON file to keep a copy or move your progress to another browser. You can review it before replacing anything.</p>
    <div class='actions'>{}{}<input hidden type='file' id='backup-file' accept='.json,application/json'></div><div role='status' class='sub' id='backup-status'></div></section>",
    button("export","", "Export Progress","outline"),button("import","","Import Progress","outline")).unwrap();
    if left > 0 {
        s += "<section class='card article'><h2>Unfinished lessons</h2><div class='unfinished'>";
        for (i, l) in LESSONS
            .iter()
            .enumerate()
            .filter(|(i, _)| done >> i & 1 == 0)
        {
            write!(
                s,
                "<a href='#learn{i}'><span class='num'>{:02}</span>{}</a>",
                i + 1,
                l.title
            )
            .unwrap();
        }
        s += "</div></section>";
    }
    write!(s,"<p class='sub'>{NOTICE}. Clearing site data or resetting progress removes your record.</p>").unwrap();
    s
}

pub fn import_preview(b: &crate::progress::Backup) -> String {
    let a = &b.assessment;
    let location = match b.last_location.as_deref() {
        Some(route) if route.starts_with("learn") => {
            let i = route[5..].parse::<usize>().unwrap();
            format!("Lesson {} · {}", i + 1, LESSONS[i].title)
        }
        Some(route) => {
            let n = route[7..].parse::<usize>().unwrap();
            format!("Project {n} · {}", crate::roadmap::PROJECTS[n - 1].short)
        }
        None => "None".into(),
    };
    let best = a.best.map_or("No score".into(), |v| format!("{v}%"));
    format!("<section class='dialog card'><h2 id='dialog-title'>Import Progress</h2>
    <p>{} of 32 lessons complete · {} bookmark{}<br>{} of 36 project checks<br>Last session · {location}</p>
    <p>Recorded attempts · {}<br>Best score · {best}<br>{} of {COUNT} answered · {}{}<br>Certificate · {}</p>
    <p>Replace all progress in this browser with this backup? This includes project checklists and certificate progress.</p>
    <div class='actions'>{}{}</div></section>",b.completed_lessons.count_ones(),b.bookmarks.count_ones(),if b.bookmarks.count_ones()==1{""}else{"s"},b.project_checklists.count_ones(),a.attempts.len(),answered(a),
    if a.submitted {"Submitted"}else{"Unsubmitted"},if a.legacy_best.is_some(){"<br>Includes a previous best score. Earlier attempt history may be incomplete."}else{""},
    if a.date.is_empty(){"Locked".into()}else{format!("Unlocked on {}",a.date)},
    button("close","","Cancel","outline"),button("replace","","Replace Progress","primary"))
}

pub fn answered(exam: &Assessment) -> usize {
    exam.answers.iter().flatten().count()
}

pub fn assessment(done: u64, exam: &Assessment) -> String {
    let mut s = heading("Final assessment");
    let back = button("completion", "plot", "Course Completion", "outline");
    let retry = button("retake", "reset", "Retake assessment", "primary");
    if exam.submitted {
        let certificate = if exam.eligible(done) {
            button("certificate", "cap", "Open certificate", "primary")
        } else {
            String::new()
        };
        let score = exam.score();
        let (color, result) = if score >= PASS {
            ("mint", "Passed")
        } else {
            ("gold", "Below 80%")
        };
        write!(
            s,
            "<section id='result' class='card article'><h2 class='{color}'>{result} · {score}%</h2>
            <p>{} of {COUNT} correct · Best score {}%. Retakes keep your highest score.</p>
            <div class='actions'>{certificate}{back}{retry}</div></section>",
            score * COUNT / 100,
            exam.best.unwrap()
        )
        .unwrap();
    } else {
        write!(s,"<section class='card article'><h2>{COUNT} questions · {PASS}% to pass</h2>
           <p>Choose one answer per question. You need 16 correct. Review explanations after submitting and retake anytime. Your best score counts. Answers stay in this browser.</p>
           <p>Use the lab’s planar 2R conventions. Measure the shoulder from +X and the elbow relative to link one. Positive angles turn counterclockwise.</p>
           <b id='answered'>{} of {COUNT} answered</b></section>",answered(exam)).unwrap();
    }
    for (i, q) in QUESTIONS.iter().enumerate() {
        write!(s,"<section class='card article question'><div class='eyebrow'>{:02} / {COUNT} · {}</div>",i+1,q.topic).unwrap();
        if exam.submitted {
            let answer = exam.answers[i].unwrap();
            let (color, label) = if answer == q.key {
                ("mint", "Correct")
            } else {
                ("gold", "Incorrect")
            };
            write!(s,"<h3>{}</h3><p><b class='{color}'>{label}</b> · You chose {}</p><p><b>Answer</b>　{}<br>{}</p>",q.prompt,q.options[answer as usize],q.options[q.key as usize],q.why).unwrap();
        } else {
            write!(s, "<fieldset><legend>{}</legend>", q.prompt).unwrap();
            for (j, opt) in q.options.iter().enumerate() {
                let checked = if exam.answers[i] == Some(j as u8) {
                    " checked"
                } else {
                    ""
                };
                write!(
                    s,
                    "<label><input type='radio' name='final{i}' value='{j}'{checked}>{opt}</label>"
                )
                .unwrap();
            }
            s += "</fieldset>";
        }
        s += "</section>";
    }
    let action = if exam.submitted {
        retry
    } else {
        button("submit", "check", "Submit assessment", "primary")
    };
    write!(s,"<p id='missing' class='error' role='alert'></p><div class='actions lower'>{action}{back}</div>").unwrap();
    s
}

pub fn certificate(done: u64, exam: &Assessment) -> String {
    let mut s = heading("Certificate of Completion");
    if !exam.eligible(done) {
        write!(s,"<section class='card article'><h2>Locked</h2><p>Complete all 32 lessons and score at least {PASS}% on the final assessment.</p>{}</section>",button("completion","plot","Course Completion","primary")).unwrap();
        return s;
    }
    write!(s,"<section class='card article personal'><h2>{TITLE}</h2><p>Completed {} · Best score {}% · {VERSION}</p>
        <p>{NOTICE}. This course has no university endorsement, proctoring or external verification.</p>
        <label for='learner'>Name on certificate</label>
        <p id='privacy'>Use up to 60 characters. Your name stays in this view and is never saved by the app or sent anywhere.</p>
        <input id='learner' type='text' autocomplete='off' spellcheck='false' aria-describedby='privacy cert-error' dir='auto'>
        <div id='cert-error' class='error' role='alert'></div>
        <div class='actions lower'>{}<button class='outline' data-act='download' disabled>Download PDF</button><button class='outline' data-act='print' disabled>Print</button></div>
        <div id='preview-status' role='status'></div></section>
        <canvas id='paper' role='img' hidden></canvas>",exam.date,exam.best.unwrap(),button("preview","eye","Preview certificate","primary")).unwrap();
    s
}
