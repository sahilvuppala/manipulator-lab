//! Stable question order and choices for local final.v1 drafts.
pub const LESSON_MASK: u64 = (1 << 32) - 1;
pub const PASS: usize = 80;
pub const COUNT: usize = 20;

pub struct Question {
    pub topic: &'static str,
    pub prompt: &'static str,
    pub options: [&'static str; 4],
    pub key: u8,
    pub why: &'static str,
}

macro_rules! question {
    ($topic:literal, $prompt:literal, $options:expr, $key:literal, $why:literal) => {
        Question {
            topic: $topic,
            prompt: $prompt,
            options: $options,
            key: $key,
            why: $why,
        }
    };
}

pub const QUESTIONS: [Question;COUNT] = [
    question!("Fundamentals", "Which pair describes the configuration of the lab’s planar arm?",
        ["Tool x and y", "Shoulder and relative elbow angles", "Link masses", "Tool speed and heading"], 1,
        "Joint coordinates specify the configuration. A tool position can correspond to two different elbow bends."),
    question!("Links and joints", "A serial chain has one revolute joint and one independent prismatic joint. A rigid tool is bolted to the last link. How many degrees of freedom does the chain have?",
        ["1","3","2","4"], 2, "One angle and one displacement vary independently. The fixed tool adds no motion."),
    question!("Links and joints", "Which joint allows independent rotation and sliding along the same axis?",
        ["Cylindrical","Helical","Revolute","Universal"], 0, "A cylindrical joint has two independent coordinates. A helical joint couples rotation and travel through its pitch."),
    question!("Architectures", "A station uses two parallel revolute axes for horizontal positioning and a vertical insertion slide. Which architecture fits?",
        ["Cartesian","Delta","Spherical","SCARA"], 3, "The SCARA’s two rotary joints position the tool in a plane and a prismatic axis handles insertion."),
    question!("Architectures", "Three articulated legs share one moving platform. What distinguishes this Delta robot from a serial arm?",
        ["Only sliding joints","Multiple closed kinematic chains","Unlimited reach","One chain from base to tool"], 1,
        "Each leg connects the base to the same platform, so its motion must satisfy all three chains."),
    question!("Workspace", "A Cartesian gantry has independent orthogonal strokes of 2 m, 0.5 m and 0.4 m. What is its ideal workspace volume?",
        ["0.4 m³","2.9 m³","1.0 m³","0.2 m³"], 0, "Multiply the sides of the rectangular workspace. 2 × 0.5 × 0.4 = 0.4 m³."),
    question!("Forward kinematics", "For lengths (2, 1) m and angles (90°, −90°), where is the tool?",
        ["(2, −1) m","(0, 1) m","(−1, 2) m","(1, 2) m"], 3, "Link one contributes (0, 2). Link two points at 90° − 90° = 0° and adds (1, 0)."),
    question!("Forward kinematics", "The shoulder turns by +20° and the relative elbow angle changes by −35°. How does the tool orientation change?",
        ["+55°","−35°","−15°","+15°"], 2, "Tool orientation is the sum of the joint angles. Its change is 20° − 35° = −15°."),
    question!("Inverse kinematics", "A target lies strictly between the folded and extended radii of a planar 2R arm. Why check both elbow branches?",
        ["Both always violate joint limits","Only one satisfies forward kinematics","The two always give the same joint angles","Joint limits may allow only one bend"], 3,
        "The cosine law permits opposite signs of the elbow sine. Both reach the point geometrically, but their joint values differ."),
    question!("Inverse kinematics", "With lengths 1.5 m and 0.5 m and unrestricted joints, which target radius is reachable?",
        ["0.5 m","1.25 m","2.25 m","0 m"], 1, "The radius must lie between |1.5 − 0.5| = 1 m and 1.5 + 0.5 = 2 m."),
    question!("Standard DH", "In a standard Denavit–Hartenberg transform, what does α describe?",
        ["Twist about the new X axis","Offset along the previous Z axis","Rotation about the previous Z axis","Length along the new X axis"], 0,
        "In order, θ and d rotate and translate about and along the old Z axis. Then a and α translate and rotate along and about the new X axis."),
    question!("Standard DH", "A standard DH row has θ = 180°, d = 0.3 m, a = 0.8 m and α = 90°. What is its translation column in metres?",
        ["(0, 0.8, 0.3)","(0.8, 0, 0.3)","(−0.8, 0, 0.3)","(−0.8, 0.3, 0)"], 2,
        "The column is (a cos θ, a sin θ, d). The final twist rotates the axes in place."),
    question!("Jacobian", "Which quantity does the position Jacobian map to instantaneous tool velocity?",
        ["Joint torque","Joint velocity","Joint acceleration","Link length"], 1,
        "Differentiating the position map gives ṗ = J(q) q̇. The current angles determine J."),
    question!("Jacobian", "At a pose with J = [[−1, −1], [1, 0]] m/rad, what tool velocity follows from rates (1, 2) rad/s?",
        ["(1, 2) m/s","(−2, 1) m/s","(3, −1) m/s","(−3, 1) m/s"], 3,
        "Multiply each row by the rate vector. The components are −1 − 2 = −3 and 1 + 0 = 1 m/s."),
    question!("Singularities", "Both links point straight along +Y. Which instantaneous tool motion is impossible with finite joint rates?",
        ["Left","Right","Down toward the base","Zero velocity"], 2,
        "Both Jacobian columns lie along X. Moving down requires bending first, even though points below the tip are reachable."),
    question!("Singularities", "For lengths 2 m and 0.5 m and relative elbow angle −30°, what is det J for the position map?",
        ["−0.5 m²","0 m²","+0.5 m²","−1 m²"], 0, "The determinant is L₁L₂ sin θ₂ = 2 × 0.5 × (−0.5). A negative determinant is still nonzero."),
    question!("Dynamics", "What does inverse dynamics compute from a specified position, velocity and acceleration?",
        ["Reachable radius","A joint path","Required actuator torques","Elbow branch"], 2,
        "Inverse dynamics sums inertial, velocity and gravity contributions to produce the required torque vector."),
    question!("Dynamics", "A 2 kg point payload sits 0.5 m horizontally to the right of the elbow. With g = 9.81 m/s², what extra elbow torque holds it still?",
        ["+9.81 N·m","−9.81 N·m","+19.62 N·m","+4.905 N·m"], 0,
        "Weight produces a clockwise moment. The actuator supplies +0.5 × 2 × 9.81 = +9.81 N·m counterclockwise."),
    question!("Dynamics", "An ideal arm starts at rest away from its joint limits. Which torque keeps it there with no external load beyond gravity?",
        ["Zero at every pose","The velocity coupling term","The negative of the holding torque","The gravity compensation vector G(q)"], 3,
        "At rest the velocity term vanishes. Setting τ = G(q) leaves zero net torque for acceleration."),
    question!("Dynamics", "The shoulder contributions from inertia, velocity coupling and gravity are 3, −1.5 and 8 N·m. What actuator torque is required?",
        ["12.5 N·m","9.5 N·m","6.5 N·m","11 N·m"], 1, "Add the signed terms in the equation of motion. 3 − 1.5 + 8 = 9.5 N·m."),
];

#[derive(Default, Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub answers: [Option<u8>; COUNT],
    pub submitted: bool,
    pub attempts: Vec<usize>,
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    pub legacy_best: Option<usize>,
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    pub best: Option<usize>,
    pub date: String,
}

impl Assessment {
    pub fn score(&self) -> usize {
        self.answers
            .iter()
            .zip(&QUESTIONS)
            .filter(|(a, q)| **a == Some(q.key))
            .count()
            * 100
            / COUNT
    }

    pub fn choose(&mut self, index: usize, choice: u8) {
        if !self.submitted && index < COUNT && choice < 4 {
            self.answers[index] = Some(choice);
        }
    }

    pub fn submit(&mut self) -> Result<(), usize> {
        if let Some(i) = self.answers.iter().position(Option::is_none) {
            return Err(i);
        }
        if self.submitted {
            return Ok(());
        }
        self.attempts.push(self.score());
        self.submitted = true;
        self.best = Some(self.score().max(self.best.unwrap_or_default()));
        Ok(())
    }

    pub fn retake(&mut self) {
        self.answers.fill(None);
        self.submitted = false;
    }

    pub fn eligible(&self, done: u64) -> bool {
        done & LESSON_MASK == LESSON_MASK && self.best.is_some_and(|s| s >= PASS)
    }

    pub fn record_completion(&mut self, done: u64, today: String) {
        if self.eligible(done) && self.date.is_empty() {
            self.date = today;
        }
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn valid(&self) -> bool {
        self.answers.iter().flatten().all(|&a| a < 4)
            && self
                .attempts
                .iter()
                .chain(&self.legacy_best)
                .all(|&v| v <= 100 && v % 5 == 0)
            && self.best == self.attempts.iter().chain(&self.legacy_best).copied().max()
            && (!self.submitted
                || (!self.answers.contains(&None) && self.attempts.last() == Some(&self.score())))
            && (self.date.is_empty()
                || (self.best.unwrap_or_default() >= PASS && valid_date(&self.date)))
    }

    pub fn decode(raw: &str) -> Option<Self> {
        if raw.starts_with('{') {
            return serde_json::from_str::<Self>(raw).ok().filter(Self::valid);
        }
        // V1.3 retained only the active answers and highest score.
        let mut parts = raw.split('|');
        let answers = parts.next()?;
        let submitted = parts.next()?.parse().ok()?;
        let best = match parts.next()? {
            "" => None,
            s => Some(s.parse().ok()?),
        };
        let date = parts.next()?;
        if answers.len() != COUNT || parts.next().is_some() {
            return None;
        }
        let mut state = Self {
            legacy_best: best,
            submitted,
            best,
            date: date.into(),
            ..Self::default()
        };
        for (a, c) in state.answers.iter_mut().zip(answers.bytes()) {
            *a = match c {
                b'-' => None,
                b'0'..=b'3' => Some(c - b'0'),
                _ => return None,
            };
        }
        if submitted {
            state.attempts.push(state.score())
        }
        state.valid().then_some(state)
    }
}

fn valid_date(date: &str) -> bool {
    if date.len() != 10
        || !date.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    {
        return false;
    }
    let year: u32 = date[..4].parse().unwrap();
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match &date[5..7] {
        "02" => 28 + u8::from(leap),
        "04" | "06" | "09" | "11" => 30,
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        _ => return false,
    };
    year > 0 && (1..=days).contains(&date[8..].parse().unwrap())
}

pub fn learner_name(raw: &str) -> Option<String> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    (name.chars().count() <= 60
        && name.chars().any(char::is_alphabetic)
        && !name.chars().any(|c| {
            c.is_control()
                || matches!(c, '<'|'>'|'@'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        }))
    .then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(a: &mut Assessment, correct: usize) {
        a.retake();
        for (i, q) in QUESTIONS.iter().enumerate() {
            a.choose(i, if i < correct { q.key } else { (q.key + 1) % 4 });
        }
        assert_eq!(a.submit(), Ok(()));
        assert_eq!(a.score(), correct * 5);
    }

    #[test]
    fn complete_questions_and_thresholds() {
        for q in QUESTIONS {
            assert!(!q.topic.is_empty() && !q.prompt.is_empty() && !q.why.is_empty());
            assert!(q.key < 4);
            for (i, option) in q.options.iter().enumerate() {
                assert!(!option.is_empty() && !q.options[..i].contains(option));
            }
        }
        for correct in 0..=COUNT {
            let mut a = Assessment::default();
            attempt(&mut a, correct);
            assert_eq!(a.eligible(LESSON_MASK), correct >= 16);
            assert_eq!(Assessment::decode(&a.encode()), Some(a));
        }
    }

    #[test]
    fn draft_roundtrip_and_invalid_data() {
        let mut a = Assessment::default();
        a.choose(0, 3);
        a.choose(1, 4);
        assert_eq!(a.submit(), Err(1));
        assert_eq!(a.best, None);
        assert_eq!(Assessment::decode(&a.encode()), Some(a));
        for raw in [
            "",
            "x|false|100|",
            "--------------------|true|100|",
            "--------------------|false|105|",
            "--------------------|false|80|<script>",
        ] {
            assert!(Assessment::decode(raw).is_none());
        }
    }

    #[test]
    fn every_lesson_required_and_date_survives_retakes() {
        let mut a = Assessment::default();
        attempt(&mut a, 16);
        for i in 0..32 {
            let missing = u64::MAX ^ (1 << i);
            assert!(!a.eligible(missing));
            a.record_completion(missing, "2026-05-01".into());
        }
        assert!(a.date.is_empty());
        a.record_completion(LESSON_MASK, "2026-05-02".into());
        a.retake();
        assert!(a.eligible(LESSON_MASK));
        attempt(&mut a, 15);
        assert_eq!(a.best, Some(80));
        attempt(&mut a, 19);
        assert_eq!(a.best, Some(95));
        a.record_completion(LESSON_MASK, "2026-05-03".into());
        assert_eq!(a.date, "2026-05-02");
        assert_eq!(Assessment::decode(&a.encode()), Some(a));
    }

    #[test]
    fn unicode_and_invalid_names() {
        assert_eq!(
            learner_name("  Zoë  李 O’Neill  ").as_deref(),
            Some("Zoë 李 O’Neill")
        );
        assert!(learner_name(&"李".repeat(60)).is_some());
        for name in [
            "  ",
            "\u{200b}",
            "<svg>",
            "a@b",
            "123",
            "A\u{202e}B",
            &"A".repeat(61),
        ] {
            assert!(learner_name(name).is_none());
        }
    }
}
