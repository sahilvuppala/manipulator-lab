//! One high-resolution canvas shared by preview, browser print and PDF.
use crate::course::{NOTICE, TITLE, URL, VERSION};
use std::io::Write;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Blob, BlobPropertyBag, CanvasRenderingContext2d, HtmlAnchorElement, HtmlCanvasElement, Url,
};

const WIDTH: u32 = 3000;
const HEIGHT: u32 = 2120;
const NAVY: &str = "#102d4b";
const BLUE: &str = "#155ca3";
const SLATE: &str = "#405970";
const GOLD: &str = "#ad7839";

pub fn draw(
    paper: &HtmlCanvasElement,
    name: &str,
    date: &str,
    score: usize,
) -> Result<(), JsValue> {
    paper.set_width(WIDTH);
    paper.set_height(HEIGHT);
    let c = paper
        .get_context("2d")?
        .ok_or(JsValue::NULL)?
        .dyn_into::<CanvasRenderingContext2d>()?;
    c.scale(2.5, 2.5)?;
    c.set_fill_style_str("#fffefa");
    c.fill_rect(0., 0., 1200., 848.);
    c.set_stroke_style_str(NAVY);
    c.set_line_width(5.);
    c.stroke_rect(23., 23., 1154., 802.);
    c.set_line_width(1.);
    c.set_stroke_style_str(GOLD);
    c.stroke_rect(34., 34., 1132., 780.);
    let line = |color: &str, x, y, u, v, width| {
        c.set_stroke_style_str(color);
        c.set_line_width(width);
        c.begin_path();
        c.move_to(x, y);
        c.line_to(u, v);
        c.stroke();
    };
    // A two-link arm and its swept arcs at the head of the page.
    c.set_line_cap("round");
    for (r, end) in [(64., -0.26), (88., -0.1)] {
        c.begin_path();
        c.arc(562., 136., r, -1.62, end)?;
        c.set_stroke_style_str("#b6c9d9");
        c.set_line_width(1.5);
        c.stroke();
    }
    line(NAVY, 545., 140., 580., 140., 5.);
    line(BLUE, 562., 133., 594., 78., 11.);
    line(GOLD, 594., 78., 642., 106., 9.);
    for (x, y, r) in [(562., 133., 9.), (594., 78., 10.), (642., 106., 6.)] {
        c.begin_path();
        c.arc(x, y, r, 0., std::f64::consts::TAU)?;
        c.set_fill_style_str("#fffefa");
        c.fill();
        c.set_stroke_style_str(NAVY);
        c.set_line_width(4.);
        c.stroke();
    }
    c.set_text_align("center");
    let text = |s: &str, font: &str, color: &str, x, y, max| {
        c.set_font(font);
        c.set_fill_style_str(color);
        c.fill_text_with_max_width(s, x, y, max)
    };
    let center = |s: &str, font: &str, color: &str, y| text(s, font, color, 600., y, 1030.);
    center("Manipulator Lab", "bold 26px Arial", BLUE, 181.)?;
    center(
        "Certificate of Completion",
        "64px Georgia, serif",
        NAVY,
        265.,
    )?;
    center("PRESENTED TO", "bold 16px Arial", SLATE, 324.)?;
    center(name, "italic 62px Georgia, serif", BLUE, 409.)?;
    line(GOLD, 206., 440., 994., 440., 1.4);
    center(
        "for completing all 32 lessons and passing the final assessment in",
        "22px Arial",
        SLATE,
        491.,
    )?;
    center(TITLE, "bold 34px Georgia, serif", NAVY, 549.)?;
    line("#c7d2dc", 130., 593., 1070., 593., 1.);
    for (x, label, value) in [
        (288., "COMPLETION DATE", date),
        (600., "BEST SCORE", &format!("{score}%")),
        (912., "COURSE VERSION", VERSION),
    ] {
        text(label, "bold 15px Arial", SLATE, x, 637., 280.)?;
        text(value, "bold 25px Arial", NAVY, x, 675., 280.)?;
    }
    line("#c7d2dc", 130., 707., 1070., 707., 1.);
    center(URL, "19px Arial", BLUE, 751.)?;
    center(NOTICE, "17px Arial", SLATE, 787.)?;
    paper.set_attribute("aria-label",&format!("Manipulator Lab Certificate of Completion. {name}. {TITLE}. Completed {date}. Best score {score}%. {VERSION}. {URL}. {NOTICE}."))
}

// A single A4 landscape page with one JPEG XObject. User text is drawn
// by the browser's font engine and never interpolated into PDF syntax.
fn pdf(jpeg: &[u8]) -> Vec<u8> {
    let mut bytes = b"%PDF-1.4\n%\xff\xff\xff\xff\n".to_vec();
    let mut offsets = Vec::new();
    let paint = "q 842 0 0 595 0 0 cm /Paper Do Q\n";
    for object in [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] /Resources << /XObject << /Paper 5 0 R >> >> /Contents 4 0 R >>",
        &format!("<< /Length {} >>\nstream\n{paint}endstream",paint.len()),
    ] {
        offsets.push(bytes.len());
        writeln!(bytes,"{} 0 obj\n{object}\nendobj",offsets.len()).unwrap();
    }
    offsets.push(bytes.len());
    writeln!(bytes,"5 0 obj\n<< /Type /XObject /Subtype /Image /Width {WIDTH} /Height {HEIGHT} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream",jpeg.len()).unwrap();
    bytes.extend_from_slice(jpeg);
    bytes.extend_from_slice(b"\nendstream\nendobj\n");
    let start = bytes.len();
    writeln!(bytes, "xref\n0 6\n0000000000 65535 f ").unwrap();
    for offset in offsets {
        writeln!(bytes, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        bytes,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    )
    .unwrap();
    bytes
}

pub fn download(paper: &HtmlCanvasElement) -> Result<(), JsValue> {
    let window = web_sys::window().unwrap();
    let data = paper.to_data_url_with_type_and_encoder_options("image/jpeg", &0.96.into())?;
    let encoded = data
        .strip_prefix("data:image/jpeg;base64,")
        .ok_or(JsValue::NULL)?;
    let jpeg: Vec<u8> = window.atob(encoded)?.chars().map(|c| c as u8).collect();
    download_bytes(
        &pdf(&jpeg),
        "application/pdf",
        "Manipulator-Lab-certificate.pdf",
    )
}

pub fn download_bytes(bytes: &[u8], mime: &str, filename: &str) -> Result<(), JsValue> {
    let window = web_sys::window().unwrap();
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let link = window
        .document()
        .unwrap()
        .create_element("a")?
        .dyn_into::<HtmlAnchorElement>()?;
    let url = Url::create_object_url_with_blob(&blob)?;
    link.set_href(&url);
    link.set_download(filename);
    link.click();
    let cleanup = wasm_bindgen::closure::Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url);
    });
    window.set_timeout_with_callback_and_timeout_and_arguments_0(cleanup.unchecked_ref(), 30000)?;
    Ok(())
}
