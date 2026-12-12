//! Authored simulations only. Never infer program output or alter an editor draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneId {
    Scope,
    Grow,
    Clone,
    Copy,
    Call,
    Return,
    Tuple,
    Read,
    Write,
    LastUse,
    Text,
    Parameter,
    Array,
}

pub struct SceneDefinition {
    pub id: SceneId,
    pub lesson: &'static str,
    pub title: &'static str,
    pub question: &'static str,
    pub choices: [&'static str; 2],
    pub answer: usize,
    pub insight: &'static str,
    pub frames: &'static [(&'static str, &'static str)],
}

use SceneId::*;

macro_rules! scene {
    ($id:ident, $lesson:literal, $title:literal, $question:literal, [$a:literal, $b:literal], $answer:literal, $insight:literal, $frames:expr) => {
        SceneDefinition {
            id: $id,
            lesson: $lesson,
            title: $title,
            question: $question,
            choices: [$a, $b],
            answer: $answer,
            insight: $insight,
            frames: $frames,
        }
    };
}

pub static SCENES: &[SceneDefinition] = &[
    scene!(
        Scope,
        "rb_c4e01",
        "The closing gate",
        "Can println! read s just outside the inner block?",
        ["Yes", "No"],
        1,
        "The closing brace ends the binding. The literal still exists, but the name s no longer reaches it.",
        &[
            ("{", "Enter the block"),
            ("let s = \"hello\";", "s → literal • hello"),
            ("}", "s out of scope • literal remains")
        ]
    ),
    scene!(
        Grow,
        "rb_c4e01_string",
        "Room to grow",
        "After s.push_str(\", world!\"), who owns the text?",
        ["Still s", "A new owner"],
        0,
        "The buffer may move as capacity grows. The binding s still owns the String.",
        &[
            ("String::from(\"hello\")", "s → hello • 5 bytes"),
            ("push_str(\", world!\")", "s → hello, world! • 13 bytes"),
            ("end of main", "Buffer released")
        ]
    ),
    scene!(
        Clone,
        "rb_c4e01_clone",
        "Twin buffers",
        "After s2 = s1.clone(), how many buffers hold hello?",
        ["One", "Two"],
        1,
        "Cloning this String allocates independent storage. Compare the hypothetical move and edit below.",
        &[
            ("let s2 = s1.clone();", "s1 → hello  •  s2 → hello"),
            ("What if s2 were mutable?", "s2.push('!') changes only s2"),
            ("Instead: let s2 = s1;", "s1 moved  •  s2 → hello")
        ]
    ),
    scene!(
        Copy,
        "rb_c4e01_copy",
        "Carbon copy",
        "After let y = x with x = 5, can x still print?",
        ["Yes", "No"],
        0,
        "The integer implements Copy. Changing a mutable copy would leave x alone.",
        &[
            ("let x = 5;", "x = 5"),
            ("let y = x;", "x = 5  •  y = 5"),
            ("What if y were mutable?", "y += 1  →  x = 5, y = 6")
        ]
    ),
    scene!(
        Call,
        "rb_c4e01_functions",
        "One-way trip",
        "Which name can main still use after both calls?",
        ["s", "x"],
        1,
        "The String moves into the function. The integer travels as a copy.",
        &[
            ("main", "s → hello"),
            ("takes_ownership(s)", "some_string → hello"),
            ("function exits", "Buffer dropped • s moved"),
            ("makes_copy(x) returns", "x = 5 remains usable")
        ]
    ),
    scene!(
        Return,
        "rb_c4e01_returns",
        "Return ticket",
        "When takes_and_gives_back(s2) returns, who owns hello?",
        ["s3", "s2"],
        0,
        "Returning the value passes ownership to a new binding. It does not revive s2.",
        &[
            ("before the call", "s2 → hello"),
            ("inside the call", "a_string → hello"),
            ("after return", "s3 → hello")
        ]
    ),
    scene!(
        Tuple,
        "rb_c4e01_tuple",
        "Two passengers",
        "Which tuple can Rust build from an owned String s?",
        ["(s, s.len())", "(s.len(), s)"],
        1,
        "Tuple fields evaluate left to right. The lesson saves the length first so it can return the String first.",
        &[
            ("calculate_length(s1)", "s → hello"),
            ("let length = s.len();", "length = 5"),
            ("(s, length)", "s2 → hello  •  len = 5")
        ]
    ),
    scene!(
        Read,
        "rb_c4e02",
        "Reading room",
        "Can two shared references read s1 at once?",
        ["Yes", "No"],
        0,
        "Readers can coexist. An exclusive write must wait until the last shared use.",
        &[
            ("calculate_length(&s1)", "One reader • s1 owns hello"),
            ("Try another &s1", "Two readers • allowed"),
            (
                "Try &mut before both reads",
                "Conflict • readers still active"
            )
        ]
    ),
    scene!(
        Write,
        "rb_c4e02_mut",
        "Write access",
        "While change still needs its &mut, can the caller also read the same String directly?",
        ["Yes", "No"],
        1,
        "The exclusive borrow gives change temporary write access. The caller observes the edit afterwards.",
        &[
            ("before change", "s → hello"),
            ("change(&mut s)", "some_string writes • exclusive"),
            ("after change", "s → hello, world")
        ]
    ),
    scene!(
        LastUse,
        "rb_c4e02_last_use",
        "One more read",
        "What if you print r1 after let r3 = &mut s, just before printing r3?",
        ["Compiles", "Conflict"],
        1,
        "That extra read keeps the shared borrow alive across the exclusive borrow. Move the last read back to free the writer.",
        &[
            ("let r1 = &s; let r2 = &s;", "Two shared readers"),
            (
                "println!(…) uses r1 and r2",
                "Last shared use in the lesson"
            ),
            ("let r3 = &mut s;", "Exclusive access begins"),
            ("println!(…) uses r3", "Last use of r3")
        ]
    ),
    scene!(
        Text,
        "rb_c4e03",
        "Byte scanner",
        "Which range selects world in hello world?",
        ["5..11", "6..11"],
        1,
        "Byte 5 is the space. The end is excluded. Try cutting through é in the alternate sample.",
        &[
            ("hello world", "0..5"),
            ("hello world", "6..11"),
            ("éclair", "0..1"),
            ("éclair", "0..2")
        ]
    ),
    scene!(
        Parameter,
        "rb_c4e03_parameters",
        "Universal socket",
        "Can first_word take both a literal and a borrowed String through &str?",
        ["Both", "Literal only"],
        0,
        "A borrowed String can coerce to &str. The function only needs a view into the text.",
        &[
            ("&my_string[0..6]", "hello␣ → hello"),
            ("&my_string", "hello world → hello"),
            ("my_string_literal", "hello world → hello")
        ]
    ),
    scene!(
        Array,
        "rb_c4e03_array",
        "Signal window",
        "How many readings does &a[1..3] borrow?",
        ["Three", "Two"],
        1,
        "Indices 1 and 2 are included. Array indices count elements, even when each element occupies several bytes.",
        &[
            ("&a[1..3]", "[2, 3]"),
            ("&a[0..3]", "[1, 2, 3]"),
            ("&a[2..5]", "[3, 4, 5]")
        ]
    ),
];

pub fn find(lesson: &str) -> Option<&'static SceneDefinition> {
    SCENES.iter().find(|s| s.lesson == lesson)
}

#[derive(Default, Clone, Copy)]
pub struct SceneState {
    pub choice: Option<usize>,
    pub step: usize,
    pub late_read: bool,
    selection: Option<(usize, usize)>,
}

#[derive(Clone, Copy)]
pub enum SceneAction {
    Predict(usize),
    Seek(usize),
    ToggleRead,
    Start(isize),
    End(isize),
    Retry,
}

impl SceneState {
    pub fn apply(&mut self, scene: &SceneDefinition, action: SceneAction) -> bool {
        if self.choice == Some(scene.answer)
            && matches!(action, SceneAction::Predict(_) | SceneAction::Retry)
        {
            return false;
        }
        match action {
            SceneAction::Predict(i) if i < scene.choices.len() => {
                self.choice = Some(i);
                self.late_read = scene.id == LastUse;
                self.step = if self.late_read { 2 } else { 0 };
                return i == scene.answer;
            }
            SceneAction::Seek(i) => {
                self.selection = None;
                self.step = i.min(scene.frames.len() - 1);
            }
            SceneAction::Start(delta) | SceneAction::End(delta)
                if matches!(scene.id, Text | Array) =>
            {
                let limit = if scene.id == Text {
                    scene.frames[self.step].0.len()
                } else {
                    5
                };
                let (a, b) = self.range(scene);
                self.selection = Some(if matches!(action, SceneAction::Start(_)) {
                    (a.saturating_add_signed(delta).min(b), b)
                } else {
                    (a, b.saturating_add_signed(delta).clamp(a, limit))
                });
            }
            SceneAction::ToggleRead if scene.id == LastUse => {
                self.late_read = !self.late_read;
                self.step = 2;
            }
            SceneAction::Retry => *self = Self::default(),
            _ => {}
        }
        false
    }
    pub fn conflict(self, scene: &SceneDefinition) -> bool {
        scene.id == LastUse && self.late_read && self.step >= 2
            || scene.id == Read && self.step == 2
    }
    pub fn caption(self, scene: &SceneDefinition) -> String {
        let (source, result) = scene.frames[self.step];
        match scene.id {
            LastUse if self.late_read => match self.step {
                0 => "r1 and r2 borrow s".into(),
                1 => "r2 finishes • r1 is used again later".into(),
                2 => "Conflict at &mut s • r1 still needed".into(),
                _ => "Extra read of r1 before r3 prints • rejected".into(),
            },
            Array => {
                let (a, b) = self.range(scene);
                format!("&a[{a}..{b}] → {:?}", &[1, 2, 3, 4, 5][a..b])
            }
            Text => {
                let (a, b) = self.range(scene);
                source.get(a..b).map_or_else(
                    || format!("{a}..{b} cuts through é • indexing here would panic"),
                    |s| format!("&s[{a}..{b}] → {s:?}"),
                )
            }
            _ => result.into(),
        }
    }
    pub fn range(self, scene: &SceneDefinition) -> (usize, usize) {
        if let Some(range) = self.selection {
            return range;
        }
        match scene.id {
            Text => [(0, 5), (6, 11), (0, 1), (0, 2)][self.step],
            Array => [(1, 3), (0, 3), (2, 5)][self.step],
            _ => (0, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_workshop_prediction_is_reversible_and_all_steps_are_readable() {
        let book = codestep::courses::bundled_courses().remove(0);
        let lessons = &book.chapters[3].lessons;
        assert_eq!(SCENES.len(), lessons.len());
        for (scene, lesson) in SCENES.iter().zip(lessons) {
            assert_eq!(scene.lesson, lesson.id);
            let mut state = SceneState::default();
            assert!(!state.apply(scene, SceneAction::Predict(1 - scene.answer)));
            state.apply(scene, SceneAction::Retry);
            assert_eq!(state.choice, None);
            assert!(state.apply(scene, SceneAction::Predict(scene.answer)));
            state.apply(scene, SceneAction::Retry);
            assert_eq!(state.choice, Some(scene.answer));
            for i in 0..=scene.frames.len() {
                state.apply(scene, SceneAction::Seek(i));
                assert!(!state.caption(scene).is_empty());
            }
        }
    }
    #[test]
    fn extra_read_conflicts_only_at_writer_and_later() {
        let scene = find("rb_c4e02_last_use").unwrap();
        let mut state = SceneState::default();
        state.apply(scene, SceneAction::Predict(1));
        assert!(state.conflict(scene));
        state.apply(scene, SceneAction::Seek(1));
        assert!(!state.conflict(scene));
        state.apply(scene, SceneAction::ToggleRead);
        assert!(!state.conflict(scene));
        state.apply(scene, SceneAction::ToggleRead);
        assert!(state.conflict(scene));
    }
    #[test]
    fn slice_controls_clamp_and_reset_on_seek() {
        for id in ["rb_c4e03", "rb_c4e03_array"] {
            let scene = find(id).unwrap();
            let mut state = SceneState::default();
            let original = state.range(scene);
            state.apply(scene, SceneAction::Start(100));
            assert_eq!(state.range(scene), (original.1, original.1));
            state.apply(scene, SceneAction::End(-100));
            assert!(!state.caption(scene).is_empty());
            state.apply(scene, SceneAction::End(100));
            assert!(!state.caption(scene).is_empty());
            state.apply(scene, SceneAction::Seek(0));
            assert_eq!(state.range(scene), original);
        }
    }
    #[test]
    fn utf8_experiment_distinguishes_bytes_from_boundaries() {
        let scene = find("rb_c4e03").unwrap();
        let mut state = SceneState::default();
        state.apply(scene, SceneAction::Seek(2));
        assert!(state.caption(scene).contains("panic"));
        state.apply(scene, SceneAction::Seek(3));
        assert!(state.caption(scene).contains('é'));
    }
}
