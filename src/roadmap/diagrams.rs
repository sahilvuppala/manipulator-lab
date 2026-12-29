//! Inline drawings share the track colour and remain available without WebGL.
pub const CAPTIONS: [&str; 9] = [
    "The D9 pulse train sets the pointer angle. Its high time carries the command.",
    "A moving wiper changes A0. The mapped angle rotates one arm joint.",
    "Each link adds a vector. The dashed projections locate the tip in the base frame.",
    "The solid and dashed elbows connect the same base and target.",
    "A cubic position curve flattens at both ends. Its slope gives speed.",
    "The camera sees a bright marker. Measure its offset from the frame centre.",
    "A publisher sends a typed message through a topic to a subscriber.",
    "A commanded angle moves the bar around the vertical axis of a fixed base.",
    "The gripper lifts the object and clears the obstacle before descending.",
];
pub fn draw(i: usize) -> String {
    let paths = match i {
        0 => {
            r#"<path d="M31 72h13V39h13v33h39V39h13v33h18m-80-44h8m-15 0h-5m30 0h5"/>
        <path class="ghost" d="M43 32v53m54-53v53M44 81h52"/>
        <path class="solid" d="M156 53l14-8h54l-13 8zm0 0h55v38h-55zm55 0 13-8v38l-13 8z"/>
        <path d="M157 61h54l13-8m-68 26h55m-42 13v6h55l11-7"/>
        <path class="solid" d="M165 52v-9q9-8 18 0v9z"/>
        <path class="bright" d="M142 24l35 15 30 16-4 6-34-15-30-16z"/><circle cx="174" cy="43" r="5" class="solid"/>
        <path d="M177 16a29 29 0 0 1 24 19m-7-3 7 3 2-7"/>"#
        }
        1 => {
            r#"<circle cx="56" cy="55" r="26" class="solid"/><circle cx="56" cy="55" r="18"/>
        <path class="bright" d="M56 55l11-14"/><path d="M34 32a32 32 0 0 1 48 5M46 80v12m10-11v11m10-12v12M88 56h40l-6-6m6 6-6 6"/>
        <path class="solid" d="M138 88h31v8h-31zM148 81l21-51 12 5-21 51zm33-58 44 25-6 10-44-24z"/>
        <circle class="solid" cx="175" cy="30" r="10"/><circle cx="175" cy="30" r="3"/><circle class="solid" cx="154" cy="82" r="8"/>
        <path d="M215 55l9 9 7-4m-9-13 12 5v4"/>"#
        }
        2 => {
            r#"<path d="M49 97V15l-4 6m4-6 4 6M38 89h186l-6-4m6 4-6 4"/>
        <path class="ghost" d="M49 56h143v33M110 24l44 0M110 24l12-12"/>
        <path class="armline" d="M49 89l61-65 82 32"/><path d="M79 89a30 30 0 0 0-9-22M137 24a25 25 0 0 1-2 10"/>
        <circle class="solid" cx="49" cy="89" r="7"/><circle class="solid" cx="110" cy="24" r="8"/><circle class="tip" cx="192" cy="56" r="5"/>
        <text x="72" y="45">L₁</text><text x="157" y="34">L₂</text><text x="200" y="49">x,y</text>"#
        }
        3 => {
            r#"<path class="ghost" d="M58 57l69 39 69-39M58 57h138M127 18v78"/><path class="armline" d="M58 57l69-39 69 39"/>
        <circle class="solid" cx="58" cy="57" r="8"/><circle class="solid" cx="127" cy="18" r="7"/><circle class="solid" cx="127" cy="96" r="7"/>
        <circle cx="196" cy="57" r="12"/><path d="M178 57h36m-18-18v36"/><circle class="tip" cx="196" cy="57" r="4"/>
        <path d="M81 44a26 26 0 0 1 0 26"/>"#
        }
        4 => {
            r#"<path d="M44 95V16m0 75h175"/><path class="ghost" d="M44 23h159v68M60 84l143-61"/>
        <path class="bright" d="M60 84C126 84 137 23 203 23"/><circle class="tip" cx="60" cy="84" r="4"/><circle class="tip" cx="203" cy="23" r="4"/>
        <path d="M90 85l82-63"/><circle class="solid" cx="131" cy="54" r="5"/><text x="30" y="24">q</text><text x="220" y="95">t</text>"#
        }
        5 => {
            r#"<path d="M51 38V19h29m99 0h29v19m0 37v19h-29M51 75v19h29"/>
        <path class="ghost" d="M65 57h129M130 28v57M130 39h36v18"/>
        <circle cx="166" cy="39" r="8" class="tip"/><path d="M151 24h30v30h-30zM123 57h14m-7-7v14"/>
        <text x="69" y="82">u, v</text>"#
        }
        6 => {
            r#"<path d="M71 55h33l-6-5m6 5-6 5m56-5h33l-6-5m6 5-6 5"/>
        <rect x="18" y="35" width="53" height="40" rx="8" class="solid"/><rect x="188" y="35" width="53" height="40" rx="8" class="solid"/>
        <circle cx="129" cy="55" r="23"/><path d="M118 48h22v14h-22zm0 0 11 8 11-8"/>
        <text x="34" y="59">pub</text><text x="204" y="59">sub</text><text x="111" y="95">topic</text>"#
        }
        7 => {
            r#"<path class="ghost" d="M29 74l95-38 107 34-95 37zM80 54l103 35M77 90l104-36"/>
        <path class="solid" d="M83 51v25c0 12 38 12 38 0V51z"/><ellipse class="solid" cx="102" cy="51" rx="19" ry="8"/>
        <path class="solid" d="M91 43l92-28 25 8-91 29-26-9v10l26 10 91-30V23m-91 29v11"/>
        <path d="M102 48V14l-4 5m4-5 4 5M70 47c-15-20 29-26 52-20l-6-5m6 5-7 3"/>"#
        }
        _ => {
            r#"<path d="M26 93h208"/><path class="solid" d="M110 93V61h37v32z"/><path class="ghost" d="M59 66V32q0-12 12-12h113q12 0 12 12v35l-5-6m5 6 5-6M184 71h24v22h-24z"/>
        <path class="solid" d="M47 71h24v22H47zM47 40h24v11H47z"/><path d="M53 50L38 66v13h5m22-29 15 16v13h-5"/>
        <path class="bright" d="M56 85l6-6"/><path d="M118 75l6-6m-6 16 16-16m-5 16 10-10"/>"#
        }
    };
    format!(
        "<svg viewBox='0 0 260 112' role='img' aria-label='{}'>{paths}</svg>",
        CAPTIONS[i]
    )
}
