use super::*;
use web_sys::FileReader;

const READ_ERROR: &str = "Could not read this file. Your progress is unchanged.";

pub(super) fn listen() {
    let reader = FileReader::new().unwrap();
    let completed = reader.clone();
    on(&reader, "loadend", move |_| {
        let Some(input) = find("backup-file") else {
            return;
        };
        if !input.has_attribute("data-reading") {
            return;
        }
        let _ = input.remove_attribute("data-reading");
        let result = completed
            .result()
            .ok()
            .and_then(|s| s.as_string())
            .ok_or(READ_ERROR)
            .and_then(|raw| Backup::parse(&raw));
        match result {
            Err(msg) => html("backup-status", msg),
            Ok(b) => with(|a| {
                html("backup-status", "");
                html("popup", &course::import_preview(&b));
                a.incoming = Some(b);
                let _ = popup().show_modal();
            }),
        }
    });
    on(&doc(), "change", move |e| {
        let Some(input) = e.target().and_then(|t| t.dyn_into::<Input>().ok()) else {
            return;
        };
        if input.id() != "backup-file" {
            return;
        }
        let Some(file) = input.files().and_then(|f| f.get(0)) else {
            return;
        };
        input.set_value("");
        if file.size() > 1048576. {
            html(
                "backup-status",
                "Choose a progress file up to 1 MiB. Your progress is unchanged.",
            );
        } else if reader.read_as_text(&file).is_err() {
            html("backup-status", READ_ERROR);
        } else {
            let _ = input.set_attribute("data-reading", "");
            html("backup-status", "Reading backup…");
        }
    });
}

impl Browser {
    fn snapshot(&self) -> Backup {
        Backup {
            format: progress::FORMAT.into(),
            version: progress::VERSION,
            completed_lessons: self.done,
            bookmarks: self.saved,
            assessment: self.exam.clone(),
            project_checklists: self.projects.bits(),
            last_location: self.location.clone(),
        }
    }

    pub(super) fn transfer(&mut self, action: &str) {
        match action {
            "export" => {
                let bytes = serde_json::to_vec(&self.snapshot()).unwrap();
                if certificate::download_bytes(
                    &bytes,
                    "application/json",
                    "Manipulator-Lab-progress.json",
                )
                .is_err()
                {
                    html(
                        "backup-status",
                        "Download unavailable. Check your browser settings.",
                    );
                } else {
                    html("backup-status", "Progress backup prepared.")
                }
            }
            "import" => {
                let input = el("backup-file").unchecked_into::<Input>();
                if !input.has_attribute("data-reading") {
                    html("backup-status", "");
                    input.click()
                }
            }
            "replace" if popup().open() => {
                let Some(b) = self.incoming.take() else {
                    return;
                };
                if persist(&b).is_err() {
                    popup().close();
                    html(
                        "backup-status",
                        "Import failed. Check browser storage and try again.",
                    );
                    return;
                }
                self.done = b.completed_lessons;
                self.saved = b.bookmarks;
                self.projects = roadmap::Progress::read(Some(&b.project_checklists.to_string()));
                self.exam = b.assessment;
                self.location = b.last_location;
                self.mount();
                html("backup-status", "Progress imported.");
                focus("h1");
            }
            _ => (),
        }
    }
}

// Read all old values before writing. Restore changed keys on quota errors.
fn persist(b: &Backup) -> Result<(), JsValue> {
    let storage = win().local_storage()?.ok_or(JsValue::NULL)?;
    let mut changes = Vec::new();
    for (key, value) in [
        ("done", b.completed_lessons.to_string()),
        ("saved", b.bookmarks.to_string()),
        (roadmap::KEY, b.project_checklists.to_string()),
        ("last", b.last_location.clone().unwrap_or_default()),
        ("final.v1", b.assessment.encode()),
    ] {
        let key = format!("manipulator-lab.v1.{key}");
        let old = storage.get_item(&key)?;
        changes.push((key, value, old));
    }
    for (i, (key, value, _)) in changes.iter().enumerate() {
        if let Err(error) = storage.set_item(key, value) {
            for (k, _, old) in changes[..i].iter().rev() {
                match old {
                    Some(v) => storage.set_item(k, v)?,
                    None => storage.remove_item(k)?,
                }
            }
            return Err(error);
        }
    }
    Ok(())
}
