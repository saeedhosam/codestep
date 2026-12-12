//! Authored transfer exercises for the bundled GPUI Fundamentals course.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static GPUI_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "gpui_g1e02_challenge_flex_panel_width",
        "g1e02",
        "Compute remaining flex_1 panel width",
        "A horizontal row has equal outer padding, a fixed sidebar, a gap, and a growing main panel (`flex_1`).",
        rules["Return the remaining width for the main panel, clamping to 0 if the window is too narrow."],
        example("flex_panel_width(720, 200, 16, 12)", "476"),
        "Sketch the row from left edge to right edge. Which widths are fixed, and what happens when they do not fit?",
        r##"fn flex_panel_width(total_width: u32, sidebar_width: u32, padding: u32, gap: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn flex_panel_width(total_width: u32, sidebar_width: u32, padding: u32, gap: u32) -> u32 {
    let fixed = padding
        .saturating_mul(2)
        .saturating_add(sidebar_width)
        .saturating_add(gap);
    total_width.saturating_sub(fixed)
}",
        [
            "assert_eq!(flex_panel_width(720, 200, 16, 12), 476);",
            "assert_eq!(flex_panel_width(244, 200, 16, 12), 0);",
            "assert_eq!(flex_panel_width(180, 200, 16, 12), 0);",
            "assert_eq!(flex_panel_width(500, 0, 0, 0), 500);",
        ],
    ),
    practice!(
        "gpui_g1e03_challenge_resolve_token",
        "g1e03",
        "Resolve semantic theme color tokens",
        "Return the 24-bit RGB token for the given status. Each pair lists the normal color first and the high-contrast color second.",
        rules["`nominal` → `0x22D3EE` or `0x67E8F9`", "`warn` → `0xFBBF24` or `0xFDE047`", "`alert` → `0xF43F5E` or `0xFB7185`", "Any other status → `0x94A3B8` or `0xE2E8F0`"],
        example("resolve_status_color(\"nominal\", false)", "0x22D3EE"),
        "Decide which pair applies first, then which shade to take from that pair.",
        r##"fn resolve_status_color(status: &str, high_contrast: bool) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn resolve_status_color(status: &str, high_contrast: bool) -> u32 {
    match (status, high_contrast) {
        ("nominal", false) => 0x22D3EE,
        ("nominal", true) => 0x67E8F9,
        ("warn", false) => 0xFBBF24,
        ("warn", true) => 0xFDE047,
        ("alert", false) => 0xF43F5E,
        ("alert", true) => 0xFB7185,
        (_, false) => 0x94A3B8,
        (_, true) => 0xE2E8F0,
    }
}"##,
        [
            r##"assert_eq!(resolve_status_color("nominal", false), 0x22D3EE);"##,
            r##"assert_eq!(resolve_status_color("nominal", true), 0x67E8F9);"##,
            r##"assert_eq!(resolve_status_color("warn", false), 0xFBBF24);"##,
            r##"assert_eq!(resolve_status_color("alert", true), 0xFB7185);"##,
            r##"assert_eq!(resolve_status_color("unknown", false), 0x94A3B8);"##,
            r####"assert_eq!(resolve_status_color("warn", true), 0xFDE047);"####,
            r####"assert_eq!(resolve_status_color("alert", false), 0xF43F5E);"####,
            r####"assert_eq!(resolve_status_color("sensor offline", true), 0xE2E8F0);"####,
        ],
    ),
    practice!(
        "gpui_g1e04_challenge_filter_alerts",
        "g1e04",
        "Filter service rows with optional alerts",
        "Each item is (name, alert).",
        rules["When alerts_only is true, return only the names whose alert is Some(...); when false, return all names in original order."],
        example(
            "API and Storage have no alert. Queue reports TIMEOUT. Show alerts only.",
            "[\"Queue\"]"
        ),
        "An alert can have an empty message. Check whether the optional value exists, not whether its text is empty.",
        r##"fn visible_alerts<'a>(
    items: &[(&'a str, Option<&'a str>)],
    alerts_only: bool,
) -> Vec<&'a str> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn visible_alerts<'a>(
    items: &[(&'a str, Option<&'a str>)],
    alerts_only: bool,
) -> Vec<&'a str> {
    items
        .iter()
        .filter(|(_, alert)| !alerts_only || alert.is_some())
        .map(|(name, _)| *name)
        .collect()
}",
        [
            r##"let items = [("API", None), ("Queue", Some("TIMEOUT")), ("Storage", None)];
assert_eq!(visible_alerts(&items, true), vec!["Queue"]);"##,
            r##"let items = [("API", None), ("Queue", Some("TIMEOUT")), ("Storage", None)];
assert_eq!(visible_alerts(&items, false), vec!["API", "Queue", "Storage"]);"##,
            r##"let items = [("API", None), ("Storage", None)];
assert!(visible_alerts(&items, true).is_empty());"##,
            "assert!(visible_alerts(&[], false).is_empty());",
            r##"assert_eq!(visible_alerts(&[("First", Some("")), ("Second", Some("DOWN"))], true), vec!["First", "Second"]);"##,
        ],
    ),
    practice!(
        "gpui_g2e01_challenge_click_selector",
        "g2e01",
        "Track selected row and cx.notify count",
        "Given a list of length len and starting selection initial (clamped to len - 1 if len > 0), process each clicked index in clicks.",
        rules["A click in bounds selects its row and counts one notification, even if the row was already selected. Ignore other clicks.", "If len == 0, return (0, 0)."],
        example("apply_clicks(0, 3, &[2, 1])", "(1, 2)"),
        "The selection and notification count are separate. What happens if the same row is clicked twice?",
        r##"fn apply_clicks(initial: usize, len: usize, clicks: &[usize]) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn apply_clicks(initial: usize, len: usize, clicks: &[usize]) -> (usize, usize) {
    if len == 0 {
        return (0, 0);
    }
    let mut selected = initial.min(len - 1);
    let mut notifies = 0;
    for &idx in clicks {
        if idx < len {
            selected = idx;
            notifies += 1;
        }
    }
    (selected, notifies)
}",
        [
            "assert_eq!(apply_clicks(0, 3, &[2, 1]), (1, 2));",
            "assert_eq!(apply_clicks(1, 3, &[5, 0, 9]), (0, 1));",
            "assert_eq!(apply_clicks(9, 2, &[]), (1, 0));",
            "assert_eq!(apply_clicks(2, 0, &[0, 1]), (0, 0));",
            "assert_eq!(apply_clicks(1, 3, &[1, 9, 1]), (1, 2));",
        ],
    ),
    practice!(
        "gpui_g2e02_challenge_store_observe",
        "g2e02",
        "Simulate store updates and observe notifications",
        "Each element in `initial` represents whether a service is online. Model store updates in plain Rust without invoking GPUI.",
        rules["For each index in toggles that is within bounds, flip that service's boolean and count one cx.notify() call.", "Return (online_count, notify_count)."],
        example("apply_store_updates(&[true, false, true], &[1])", "(3, 1)"),
        "Try flipping the same service twice. Does the final online count tell you how many notifications happened?",
        r##"fn apply_store_updates(initial: &[bool], toggles: &[usize]) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn apply_store_updates(initial: &[bool], toggles: &[usize]) -> (usize, usize) {
    let mut states = initial.to_vec();
    let mut notifies = 0;
    for &idx in toggles {
        if let Some(flag) = states.get_mut(idx) {
            *flag = !*flag;
            notifies += 1;
        }
    }
    let online = states.into_iter().filter(|&ok| ok).count();
    (online, notifies)
}",
        [
            "assert_eq!(apply_store_updates(&[true, false, true], &[1]), (3, 1));",
            "assert_eq!(apply_store_updates(&[true, false], &[0, 0, 4]), (1, 2));",
            "assert_eq!(apply_store_updates(&[false, false], &[0, 1]), (2, 2));",
            "assert_eq!(apply_store_updates(&[], &[0]), (0, 0));",
        ],
    ),
    practice!(
        "gpui_g2e03_challenge_event_queue",
        "g2e03",
        "Maintain a bounded event bus log",
        "Format each event as \"[BUS] {ev}\" and keep at most the newest max_len entries in chronological order (oldest-to-newest).",
        rules["Return an empty Vec if max_len is 0."],
        example(
            "collect_event_log(&[\"A\", \"B\", \"C\", \"D\"], 2)",
            "[\"[BUS] C\", \"[BUS] D\"]"
        ),
        "Mark the entries that survive a small limit. Do you need to format the discarded ones?",
        r##"fn collect_event_log(events: &[&str], max_len: usize) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn collect_event_log(events: &[&str], max_len: usize) -> Vec<String> {
    if max_len == 0 {
        return Vec::new();
    }
    let start = events.len().saturating_sub(max_len);
    events[start..]
        .iter()
        .map(|ev| format!("[BUS] {ev}"))
        .collect()
}"##,
        [
            r##"assert_eq!(
    collect_event_log(&["A", "B", "C", "D"], 2),
    vec!["[BUS] C", "[BUS] D"]
);"##,
            r##"assert_eq!(
    collect_event_log(&["READY", "FOCUS"], 4),
    vec!["[BUS] READY", "[BUS] FOCUS"]
);"##,
            r##"assert!(collect_event_log(&["A", "B"], 0).is_empty());"##,
            "assert!(collect_event_log(&[], 3).is_empty());",
        ],
    ),
    practice!(
        "g3e01_challenge_badge_builder",
        "g3e01",
        "Configure a RenderOnce badge builder",
        "Complete the `BadgeSpec` builder in the starter. The badge owns the label from `new` and takes an `&'static str` in `tone`. The builder methods return the badge; `render_tag` consumes it.",
        rules["Default tone is \"NOMINAL\" and compact is false.", "Normal render_tag returns \"[TONE] label\"; compact returns \"[TONE:C] label\"."],
        example(
            "BadgeSpec::new(\"API\").render_tag()",
            "\"[NOMINAL] API\""
        ),
        "Each builder call hands the badge back to the next call. Only the last call needs to create a string.",
        r##"pub struct BadgeSpec {
    label: String,
    tone: &'static str,
    compact: bool,
}

impl BadgeSpec {
    pub fn new(label: &str) -> Self {
        todo!("Replace this with your code");
    }

    pub fn tone(mut self, tone: &'static str) -> Self {
        todo!("Replace this with your code");
    }

    pub fn compact(mut self) -> Self {
        todo!("Replace this with your code");
    }

    pub fn render_tag(self) -> String {
        todo!("Replace this with your code");
    }
}
"##,
        "",
        r##"pub struct BadgeSpec {
    label: String,
    tone: &'static str,
    compact: bool,
}

impl BadgeSpec {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            tone: "NOMINAL",
            compact: false,
        }
    }

    pub fn tone(mut self, tone: &'static str) -> Self {
        self.tone = tone;
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn render_tag(self) -> String {
        if self.compact {
            format!("[{}:C] {}", self.tone, self.label)
        } else {
            format!("[{}] {}", self.tone, self.label)
        }
    }
}
"##,
        [
            r##"assert_eq!(BadgeSpec::new("API").render_tag(), "[NOMINAL] API");"##,
            r##"assert_eq!(BadgeSpec::new("BACKGROUND-QUEUE").tone("CAUTION").compact().render_tag(), "[CAUTION:C] BACKGROUND-QUEUE");"##,
            r##"assert_eq!(BadgeSpec::new("CORE").tone("CRITICAL").render_tag(), "[CRITICAL] CORE");"##,
        ],
    ),
    practice!(
        "g3e02_challenge_panel_slots",
        "g3e02",
        "Compute card slot child budget",
        "Complete the `PanelLayout` builder to calculate a panel’s total height.",
        rules["Include padding at the top and bottom.", "Add the optional header height and all child heights. Setting the header again replaces it; extending children appends to the existing list. Assume the total fits in `u32`.", "Add one gap between adjacent sections, counting the header as a section."],
        example(
            "PanelLayout::new(16, 8) with no sections",
            "Total height of 32"
        ),
        "Draw panels with zero, one, and three sections. Count the gaps, not the sections.",
        r##"pub struct PanelLayout {
    padding: u32,
    gap: u32,
    header_height: Option<u32>,
    children: Vec<u32>,
}

impl PanelLayout {
    pub fn new(padding: u32, gap: u32) -> Self {
        todo!("Replace this with your code");
    }

    pub fn header_slot(mut self, height: u32) -> Self {
        todo!("Replace this with your code");
    }

    pub fn extend_children(&mut self, heights: impl IntoIterator<Item = u32>) {
        todo!("Replace this with your code");
    }

    pub fn total_height(&self) -> u32 {
        todo!("Replace this with your code");
    }
}
"##,
        "",
        r##"pub struct PanelLayout {
    padding: u32,
    gap: u32,
    header_height: Option<u32>,
    children: Vec<u32>,
}

impl PanelLayout {
    pub fn new(padding: u32, gap: u32) -> Self {
        Self {
            padding,
            gap,
            header_height: None,
            children: Vec::new(),
        }
    }

    pub fn header_slot(mut self, height: u32) -> Self {
        self.header_height = Some(height);
        self
    }

    pub fn extend_children(&mut self, heights: impl IntoIterator<Item = u32>) {
        self.children.extend(heights);
    }

    pub fn total_height(&self) -> u32 {
        let header = self.header_height.unwrap_or(0);
        let child_sum: u32 = self.children.iter().sum();
        let sections = self.children.len() as u32 + u32::from(self.header_height.is_some());
        let gaps = sections.saturating_sub(1) * self.gap;
        self.padding * 2 + header + child_sum + gaps
    }
}
"##,
        [
            "let mut p = PanelLayout::new(16, 8).header_slot(24); p.extend_children([20, 30]); assert_eq!(p.total_height(), 32 + 24 + 50 + 16);",
            "let p = PanelLayout::new(16, 8); assert_eq!(p.total_height(), 32);",
            "let mut p = PanelLayout::new(10, 6); p.extend_children([40]); assert_eq!(p.total_height(), 60);",
            "let mut p = PanelLayout::new(4, 2).header_slot(100).header_slot(3); p.extend_children([7]); p.extend_children([11]); assert_eq!(p.total_height(), 33);",
        ],
    ),
    practice!(
        "g3e04_challenge_split_breakpoints",
        "g3e04",
        "Resolve responsive split pane widths",
        "Return `(sidebar_w, main_w, inspector_w)`.",
        rules["Below 760.0 return (0.0, viewport_w.max(0.0), 0.0).", "For 760.0..1080.0 return (220.0, viewport_w - 220.0, 0.0).", "At 1080.0+ sidebar is 240.0, inspector is 280.0 if show_inspector else 0.0, and main gets the rest."],
        example("split_panes(640.0, true)", "(0.0, 640.0, 0.0)"),
        "Check the width exactly on each breakpoint. The main pane gets what the other panes leave.",
        r##"pub fn split_panes(viewport_w: f32, show_inspector: bool) -> (f32, f32, f32) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"pub fn split_panes(viewport_w: f32, show_inspector: bool) -> (f32, f32, f32) {
    let w = viewport_w.max(0.0);
    if w < 760.0 {
        (0.0, w, 0.0)
    } else if w < 1080.0 {
        (220.0, (w - 220.0).max(0.0), 0.0)
    } else {
        let insp = if show_inspector { 280.0 } else { 0.0 };
        (240.0, (w - 240.0 - insp).max(0.0), insp)
    }
}
"##,
        [
            "assert_eq!(split_panes(640.0, true), (0.0, 640.0, 0.0));",
            "assert_eq!(split_panes(900.0, true), (220.0, 680.0, 0.0));",
            "assert_eq!(split_panes(1280.0, true), (240.0, 760.0, 280.0));",
            "assert_eq!(split_panes(1280.0, false), (240.0, 1040.0, 0.0));",
            "assert_eq!(split_panes(760.0, false), (220.0, 540.0, 0.0));",
            "assert_eq!(split_panes(1080.0, true), (240.0, 560.0, 280.0));",
        ],
    ),
    practice!(
        "g4e01_challenge_dropdown_controller",
        "g4e01",
        "Manage dropdown open and selection state",
        "Complete `DropdownState` so a user can open the menu, choose an option and dismiss it.",
        rules["Start closed with the first option selected. An empty menu has an empty label.", "Toggle changes the open state. Clicking outside closes the menu.", "Selection always closes the menu. Only a valid index changes the label and returns `true`."],
        example(
            "Open [Overview, Metrics, Settings] and select index 2.",
            "Returns true, displays Settings and closes."
        ),
        "Open state and selected option are separate. What changes if a click cannot select anything?",
        r##"pub struct DropdownState {
    options: Vec<&'static str>,
    selected: usize,
    open: bool,
}

impl DropdownState {
    pub fn new(options: Vec<&'static str>) -> Self {
        todo!("Replace this with your code");
    }

    pub fn toggle(&mut self) {
        todo!("Replace this with your code");
    }

    pub fn select(&mut self, index: usize) -> bool {
        todo!("Replace this with your code");
    }

    pub fn click_outside(&mut self) {
        todo!("Replace this with your code");
    }

    pub fn is_open(&self) -> bool {
        todo!("Replace this with your code");
    }

    pub fn current_label(&self) -> &'static str {
        todo!("Replace this with your code");
    }
}
"##,
        "",
        r##"pub struct DropdownState {
    options: Vec<&'static str>,
    selected: usize,
    open: bool,
}

impl DropdownState {
    pub fn new(options: Vec<&'static str>) -> Self {
        Self {
            options,
            selected: 0,
            open: false,
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn select(&mut self, index: usize) -> bool {
        self.open = false;
        if index < self.options.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }

    pub fn click_outside(&mut self) {
        self.open = false;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn current_label(&self) -> &'static str {
        self.options.get(self.selected).copied().unwrap_or("")
    }
}
"##,
        [
            r##"let mut d = DropdownState::new(vec!["Overview", "Metrics", "Settings"]); assert!(!d.is_open()); d.toggle(); assert!(d.is_open()); assert!(d.select(2)); assert!(!d.is_open()); assert_eq!(d.current_label(), "Settings");"##,
            r##"let mut d = DropdownState::new(vec!["Overview", "Metrics"]); d.toggle(); d.click_outside(); assert!(!d.is_open()); assert_eq!(d.current_label(), "Overview");"##,
            r##"let mut d = DropdownState::new(vec!["Overview"]); d.toggle(); assert!(!d.select(5)); assert!(!d.is_open()); assert_eq!(d.current_label(), "Overview");"##,
        ],
    ),
    practice!(
        "g4e03_challenge_modal_focus_stack",
        "g4e03",
        "Save and restore focus across modals",
        "Track the active control in `FocusStack` while users open and close nested dialogs.",
        rules["Start with no active control. Calling `focus` sets the active ID.", "Opening a modal saves the current focus, if any, then focuses the modal.", "Closing restores the most recent saved ID, or `None` if the stack is empty."],
        example(
            "Focus settings-button, open settings-dialog, and close it.",
            "Focus returns to settings-button."
        ),
        "Open two dialogs on paper, then close them in reverse order. Which control gets focus after each close?",
        r##"pub struct FocusStack {
    active: Option<&'static str>,
    saved: Vec<&'static str>,
}

impl FocusStack {
    pub fn new() -> Self {
        todo!("Replace this with your code");
    }

    pub fn focus(&mut self, id: &'static str) {
        todo!("Replace this with your code");
    }

    pub fn open_modal(&mut self, modal_id: &'static str) {
        todo!("Replace this with your code");
    }

    pub fn close_modal(&mut self) {
        todo!("Replace this with your code");
    }

    pub fn active(&self) -> Option<&'static str> {
        todo!("Replace this with your code");
    }
}
"##,
        "",
        r##"pub struct FocusStack {
    active: Option<&'static str>,
    saved: Vec<&'static str>,
}

impl FocusStack {
    pub fn new() -> Self {
        Self {
            active: None,
            saved: Vec::new(),
        }
    }

    pub fn focus(&mut self, id: &'static str) {
        self.active = Some(id);
    }

    pub fn open_modal(&mut self, modal_id: &'static str) {
        if let Some(prev) = self.active {
            self.saved.push(prev);
        }
        self.active = Some(modal_id);
    }

    pub fn close_modal(&mut self) {
        self.active = self.saved.pop();
    }

    pub fn active(&self) -> Option<&'static str> {
        self.active
    }
}
"##,
        [
            r##"let mut fs = FocusStack::new(); fs.focus("settings-button"); fs.open_modal("settings-dialog"); assert_eq!(fs.active(), Some("settings-dialog")); fs.close_modal(); assert_eq!(fs.active(), Some("settings-button"));"##,
            r##"let mut fs = FocusStack::new(); fs.open_modal("first"); fs.open_modal("second"); assert_eq!(fs.active(), Some("second")); fs.close_modal(); assert_eq!(fs.active(), Some("first")); fs.close_modal(); assert_eq!(fs.active(), None);"##,
            r##"let mut fs = FocusStack::new(); fs.close_modal(); assert_eq!(fs.active(), None);"##,
        ],
    ),
    practice!(
        "g4e04_challenge_bounded_toast_queue",
        "g4e04",
        "Enforce a bounded toast notification queue",
        "Complete `ToastQueue` to keep a bounded list of notifications in arrival order.",
        rules["Store each ID and severity. Dismiss notifications by ID.", "When full, remove the oldest notification before adding another.", "At zero capacity, ignore new notifications."],
        example("Capacity 3, push IDs 1, 2, 3, 4", "[2, 3, 4]"),
        "Think of a full queue from oldest to newest. Which end receives the next toast, and which makes space?",
        r##"pub struct ToastQueue {
    max_len: usize,
    items: Vec<(u32, &'static str)>,
}

impl ToastQueue {
    pub fn new(max_len: usize) -> Self {
        todo!("Replace this with your code");
    }

    pub fn push(&mut self, id: u32, severity: &'static str) {
        todo!("Replace this with your code");
    }

    pub fn dismiss(&mut self, id: u32) {
        todo!("Replace this with your code");
    }

    pub fn active_ids(&self) -> Vec<u32> {
        todo!("Replace this with your code");
    }
}
"##,
        "",
        r##"pub struct ToastQueue {
    max_len: usize,
    items: Vec<(u32, &'static str)>,
}

impl ToastQueue {
    pub fn new(max_len: usize) -> Self {
        Self {
            max_len,
            items: Vec::new(),
        }
    }

    pub fn push(&mut self, id: u32, severity: &'static str) {
        if self.max_len == 0 {
            return;
        }
        if self.items.len() >= self.max_len {
            self.items.remove(0);
        }
        self.items.push((id, severity));
    }

    pub fn dismiss(&mut self, id: u32) {
        self.items.retain(|(item_id, _)| *item_id != id);
    }

    pub fn active_ids(&self) -> Vec<u32> {
        self.items.iter().map(|(id, _)| *id).collect()
    }
}
"##,
        [
            r##"let mut q = ToastQueue::new(3); q.push(1, "Info"); q.push(2, "Warn"); q.push(3, "Crit"); q.push(4, "Info"); assert_eq!(q.active_ids(), vec![2, 3, 4]);"##,
            r##"let mut q = ToastQueue::new(3); q.push(10, "Info"); q.push(20, "Warn"); q.dismiss(10); assert_eq!(q.active_ids(), vec![20]);"##,
            r##"let mut q = ToastQueue::new(0); q.push(1, "Info"); assert!(q.active_ids().is_empty());"##,
        ],
    ),
    practice!(
        "g5e02_challenge_key_context_match",
        "g5e02",
        "Match a keybinding context stack",
        "Return true if binding_ctx is None (global binding) or if its context name appears anywhere in active_stack (case-sensitive).",
        example(
            "matches_context(Some(\"Palette\"), &[\"Dashboard\", \"Palette\"])",
            "true"
        ),
        "A global binding still works when the stack is empty.",
        r##"fn matches_context(binding_ctx: Option<&str>, active_stack: &[&str]) -> bool {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn matches_context(binding_ctx: Option<&str>, active_stack: &[&str]) -> bool {
    match binding_ctx {
        None => true,
        Some(ctx) => active_stack.contains(&ctx),
    }
}
"##,
        [
            r##"assert!(matches_context(Some("Palette"), &["Dashboard", "Palette"]));"##,
            r##"assert!(matches_context(None, &["Dashboard"]));"##,
            r##"assert!(!matches_context(Some("Palette"), &["Dashboard"]));"##,
            r##"assert!(!matches_context(Some("Dashboard"), &[]));"##,
            r##"assert!(matches_context(None, &[])); assert!(!matches_context(Some("palette"), &["Palette"]));"##,
        ],
    ),
    practice!(
        "g5e03_challenge_fuzzy_command_score",
        "g5e03",
        "Score a fuzzy palette query",
        "Find the query characters in order after lowercasing both strings. Scan left to right, taking the first available match for each query character; don't look for a higher-scoring match.",
        rules["Return `Some(0)` for an empty query, or `None` if the whole query doesn't match. Each matching character scores `10 + 4 * streak`. The streak starts at 1 and resets on a skipped character. Add 12 at the start of the string or immediately after a space or colon."],
        example("fuzzy_score(\"rv\", \"Reports: View\")", "Some(52)"),
        "Trace a query that matches with a gap. Keep your place in the query separate from the current streak.",
        r##"fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let c: Vec<char> = candidate.to_lowercase().chars().collect();
    let (mut qi, mut score, mut streak) = (0usize, 0i32, 0i32);
    for (ci, &ch) in c.iter().enumerate() {
        if qi < q.len() && ch == q[qi] {
            streak += 1;
            let boundary = ci == 0 || c[ci - 1] == ' ' || c[ci - 1] == ':';
            score += 10 + streak * 4 + if boundary { 12 } else { 0 };
            qi += 1;
        } else {
            streak = 0;
        }
    }
    (qi == q.len()).then_some(score)
}
"##,
        [
            r####"// Each letter starts a word: (10 + 4 + 12) + (10 + 4 + 12).
assert_eq!(fuzzy_score("rv", "Reports: View"), Some(52));"####,
            r##"assert_eq!(fuzzy_score("", "Reports: View"), Some(0));"##,
            r##"assert!(fuzzy_score("rep", "Reports: View").unwrap() > fuzzy_score("rpt", "Reports: View").unwrap());"##,
            r##"assert_eq!(fuzzy_score("xyz", "Reports: View"), None);"##,
            r####"// The third consecutive match after the word boundary brings the streak to 3.
assert_eq!(fuzzy_score("REP", "Reports: View"), Some(66));"####,
            r##"assert_eq!(fuzzy_score("ab", "xab: ab"), Some(32));"##,
        ],
    ),
    practice!(
        "g5e04_challenge_tab_cycle",
        "g5e04",
        "Wrap workspace tab cycling",
        "Start at `current` modulo `count` and move by `delta` steps, wrapping at either end. Positive steps go forward and negative steps go backward.",
        rules["Return 0 when count is 0."],
        example("cycle_tab(0, 3, -1)", "2"),
        "A negative remainder is not a tab index. Try one step back from tab zero.",
        r##"fn cycle_tab(current: usize, count: usize, delta: isize) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn cycle_tab(current: usize, count: usize, delta: isize) -> usize {
    if count == 0 {
        return 0;
    }
    (current as i128 + delta as i128).rem_euclid(count as i128) as usize
}
"##,
        [
            "assert_eq!(cycle_tab(0, 3, -1), 2);",
            "assert_eq!(cycle_tab(2, 3, 1), 0);",
            "assert_eq!(cycle_tab(1, 4, -6), 3);",
            "assert_eq!(cycle_tab(2, 0, 1), 0);",
        ],
    ),
    practice!(
        "g6e01_challenge_clamp_radar_point",
        "g6e01",
        "Clamp radar blip coordinates",
        "Clamp normalized offset to [-1.0, 1.0], clamp radius to at least 0.0, and return center + clamped_offset * clamped_radius.",
        example("radar_pixel(100.0, 0.5, 40.0)", "120.0"),
        "Think of offsets -1 and 1 as left and right edges. Where should a non-positive radius put the blip?",
        r##"fn radar_pixel(center: f32, offset: f32, radius: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn radar_pixel(center: f32, offset: f32, radius: f32) -> f32 {
    center + offset.clamp(-1.0, 1.0) * radius.max(0.0)
}
"##,
        [
            "assert!((radar_pixel(100.0, 0.5, 40.0) - 120.0).abs() < 1e-4);",
            "assert!((radar_pixel(100.0, 1.8, 40.0) - 140.0).abs() < 1e-4);",
            "assert!((radar_pixel(100.0, -2.5, 40.0) - 60.0).abs() < 1e-4);",
            "assert!((radar_pixel(50.0, 0.5, -10.0) - 50.0).abs() < 1e-4);",
        ],
    ),
    practice!(
        "g6e02_challenge_normalize_sparkline",
        "g6e02",
        "Normalize a telemetry series",
        "Map each sample linearly into `0.0..=1.0` using the minimum and maximum. Assume finite samples and a representable range.",
        rules["Return an empty vector for no samples. If maximum minus minimum is less than `1e-5`, return `0.5` for every sample. Keep the number and order of samples."],
        example("normalize_series(&[2.0, 2.0])", "[0.5, 0.5]"),
        "The minimum is the new zero and the maximum is the new one. A nearly flat series needs a separate rule.",
        r##"fn normalize_series(samples: &[f32]) -> Vec<f32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn normalize_series(samples: &[f32]) -> Vec<f32> {
    if samples.is_empty() {
        return Vec::new();
    }
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for &v in samples {
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    let span = max_v - min_v;
    if span < 1e-5 {
        return vec![0.5; samples.len()];
    }
    samples
        .iter()
        .map(|&v| ((v - min_v) / span).clamp(0.0, 1.0))
        .collect()
}
"##,
        [
            "let out = normalize_series(&[10.0, 20.0, 30.0]); assert!((out[0] - 0.0).abs() < 1e-4 && (out[1] - 0.5).abs() < 1e-4 && (out[2] - 1.0).abs() < 1e-4);",
            "assert!(normalize_series(&[]).is_empty());",
            "assert_eq!(normalize_series(&[42.0, 42.0, 42.0]), vec![0.5, 0.5, 0.5]);",
            "let neg = normalize_series(&[-20.0, 0.0, 20.0]); assert!((neg[1] - 0.5).abs() < 1e-4);",
            "assert_eq!(normalize_series(&[0.000001, 0.0]), vec![0.5, 0.5]);",
            "assert_eq!(normalize_series(&[5.0, 1.0, 3.0]), vec![1.0, 0.0, 0.5]);",
        ],
    ),
    practice!(
        "g6e03_challenge_hover_gauge_value",
        "g6e03",
        "Map cursor X to sample index",
        "Return None if len == 0 or width <= 0.0.",
        rules["Place the samples evenly from the left edge to the right edge, and return the index of the nearest sample. Clamp out-of-track positions to the nearest edge and round ties up."],
        example("hover_sample_index(70.0, 20.0, 100.0, 5)", "Some(2)"),
        "Convert the cursor into a fraction across the track. Five samples have four gaps between them.",
        r##"fn hover_sample_index(
    cursor_x: f32,
    origin_x: f32,
    width: f32,
    len: usize,
) -> Option<usize> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn hover_sample_index(
    cursor_x: f32,
    origin_x: f32,
    width: f32,
    len: usize,
) -> Option<usize> {
    if len == 0 || width <= 0.0 {
        return None;
    }
    let ratio = ((cursor_x - origin_x) / width).clamp(0.0, 1.0);
    let idx = (ratio * (len - 1) as f32).round() as usize;
    Some(idx.min(len - 1))
}
"##,
        [
            "assert_eq!(hover_sample_index(70.0, 20.0, 100.0, 5), Some(2));",
            "assert_eq!(hover_sample_index(50.0, 10.0, 100.0, 0), None);",
            "assert_eq!(hover_sample_index(50.0, 10.0, 0.0, 5), None);",
            "assert_eq!(hover_sample_index(0.0, 20.0, 100.0, 5), Some(0));",
            "assert_eq!(hover_sample_index(180.0, 20.0, 100.0, 5), Some(4));",
            "assert_eq!(hover_sample_index(25.0, 0.0, 100.0, 3), Some(1));",
            "assert_eq!(hover_sample_index(75.0, 0.0, 100.0, 1), Some(0));",
        ],
    ),
    practice!(
        "gpui_g7e01_visible_window",
        "g7e01",
        "Compute virtualized visible row range",
        "Return the range of rows to render. Treat negative scroll distance as zero, include partially visible rows, and add up to `overscan` rows on both ends. The end is exclusive; clamp both ends to the row count.",
        rules["Return 0..0 when total_rows is 0 or row_height <= 0.0 or viewport_height <= 0.0."],
        example("visible_range(10_000, 0.0, 24.0, 240.0, 2)", "0..12"),
        "Draw a viewport that cuts through two rows. Count the partially visible rows before adding extra rows at each end.",
        r##"fn visible_range(
    total_rows: usize,
    scroll_y: f32,
    row_height: f32,
    viewport_height: f32,
    overscan: usize,
) -> std::ops::Range<usize> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn visible_range(
    total_rows: usize,
    scroll_y: f32,
    row_height: f32,
    viewport_height: f32,
    overscan: usize,
) -> std::ops::Range<usize> {
    if total_rows == 0 || row_height <= 0.0 || viewport_height <= 0.0 {
        return 0..0;
    }
    let offset = scroll_y.max(0.0);
    let first = (offset / row_height).floor() as usize;
    let last = ((offset + viewport_height) / row_height).ceil() as usize;
    let start = first.saturating_sub(overscan).min(total_rows);
    let end = last.saturating_add(overscan).min(total_rows);
    start..end
}
"##,
        [
            "assert_eq!(visible_range(10_000, 0.0, 24.0, 240.0, 2), 0..12);",
            "assert_eq!(visible_range(10_000, 120.0, 24.0, 100.0, 1), 4..11);",
            "assert_eq!(visible_range(15, 300.0, 24.0, 120.0, 3), 9..15);",
            "assert_eq!(visible_range(0, 50.0, 24.0, 240.0, 2), 0..0);",
            "assert_eq!(visible_range(100, -40.0, 20.0, 25.0, 1), 0..3);",
        ],
    ),
    practice!(
        "gpui_g7e02_sticky_follow",
        "g7e02",
        "Update sticky bottom-follow state",
        "In GPUI ScrollHandle, offset_y is <= 0.0 as you scroll down and max_offset_y is positive when scrollable.",
        rules["If max_offset_y <= 0.0, return true.", "If scrolled_up is true, return false.", "Otherwise return true when the viewport is within threshold pixels of the bottom (-offset_y + threshold >= max_offset_y)."],
        example("next_follow_state(-485.0, 500.0, 16.0, false)", "true"),
        "If the list cannot scroll, it is already at the bottom. Otherwise an explicit upward scroll matters even close to the bottom.",
        r##"fn next_follow_state(
    offset_y: f32,
    max_offset_y: f32,
    threshold: f32,
    scrolled_up: bool,
) -> bool {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn next_follow_state(
    offset_y: f32,
    max_offset_y: f32,
    threshold: f32,
    scrolled_up: bool,
) -> bool {
    if max_offset_y <= 0.0 {
        return true;
    }
    if scrolled_up {
        return false;
    }
    (-offset_y + threshold) >= max_offset_y
}
"##,
        [
            "assert!(next_follow_state(-485.0, 500.0, 16.0, false));",
            "assert!(!next_follow_state(-485.0, 500.0, 16.0, true));",
            "assert!(!next_follow_state(-300.0, 500.0, 16.0, false));",
            "assert!(next_follow_state(0.0, 0.0, 16.0, true));",
        ],
    ),
    practice!(
        "gpui_g7e04_debounce_guard",
        "g7e04",
        "Guard async search results by generation",
        "Commit matches into committed and return true only when result_gen equals active_gen.",
        rules["Ignore stale results without modifying committed and return false."],
        example(
            "Active generation 4, result 3, committed [1, 2], new [9]",
            "false, leaving [1, 2] unchanged"
        ),
        "A result can arrive after its search was replaced. Which number identifies the search that requested it?",
        r##"fn accept_search_result(
    active_gen: u64,
    result_gen: u64,
    matches: Vec<usize>,
    committed: &mut Vec<usize>,
) -> bool {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn accept_search_result(
    active_gen: u64,
    result_gen: u64,
    matches: Vec<usize>,
    committed: &mut Vec<usize>,
) -> bool {
    if result_gen != active_gen {
        return false;
    }
    *committed = matches;
    true
}
"##,
        [
            "let mut out = vec![1, 2]; assert!(accept_search_result(4, 4, vec![7, 8], &mut out)); assert_eq!(out, vec![7, 8]);",
            "let mut out = vec![1, 2]; assert!(!accept_search_result(4, 3, vec![9], &mut out)); assert_eq!(out, vec![1, 2]);",
            "let mut out = vec![5]; assert!(accept_search_result(1, 1, vec![], &mut out)); assert!(out.is_empty());",
        ],
    ),
    practice!(
        "gpui_g8e01_meter_fill_width",
        "g8e01",
        "Clamp and scale custom element meter width",
        "Return the filled width. Subtract padding at both ends; treat negative or non-finite padding as zero and clamp the remaining track width to zero or more. Clamp the fill ratio to `0.0..=1.0`. Return zero if the bounds width or ratio is not finite.",
        example("meter_fill_width(220.0, 0.5, 10.0)", "100.0"),
        "The track has padding at both ends. Which inputs cannot describe a usable width or fill fraction?",
        r##"fn meter_fill_width(bounds_width: f32, ratio: f32, padding: f32) -> f32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn meter_fill_width(bounds_width: f32, ratio: f32, padding: f32) -> f32 {
    if !bounds_width.is_finite() || !ratio.is_finite() {
        return 0.0;
    }
    let pad = if padding.is_finite() { padding.max(0.0) } else { 0.0 };
    let inner = (bounds_width - 2.0 * pad).max(0.0);
    inner * ratio.clamp(0.0, 1.0)
}
"##,
        [
            "assert_eq!(meter_fill_width(220.0, 0.5, 10.0), 100.0);",
            "assert_eq!(meter_fill_width(100.0, 1.8, 0.0), 100.0);",
            "assert_eq!(meter_fill_width(10.0, 0.5, 8.0), 0.0);",
            "assert_eq!(meter_fill_width(120.0, f32::NAN, 4.0), 0.0);",
            "assert_eq!(meter_fill_width(120.0, 0.25, f32::INFINITY), 30.0);",
        ],
    ),
    practice!(
        "gpui_g8e02_window_sync_dispatch",
        "g8e02",
        "Collect stale windows after store update",
        "Each tuple is (window_id, observed_version).",
        rules["Return the IDs of all windows whose observed_version is strictly less than store_version, preserving input order."],
        example(
            "windows_to_notify(&[(1, 5), (2, 4), (3, 2)], 5)",
            "vec![2, 3]"
        ),
        "A window at the same version is current. A window at a later version isn't stale either.",
        r##"fn windows_to_notify(window_versions: &[(u64, u64)], store_version: u64) -> Vec<u64> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn windows_to_notify(window_versions: &[(u64, u64)], store_version: u64) -> Vec<u64> {
    window_versions
        .iter()
        .filter(|&&(_, observed)| observed < store_version)
        .map(|&(id, _)| id)
        .collect()
}
"##,
        [
            "assert_eq!(windows_to_notify(&[(1, 5), (2, 4), (3, 2)], 5), vec![2, 3]);",
            "assert_eq!(windows_to_notify(&[(10, 7), (20, 9)], 7), Vec::<u64>::new());",
            "assert_eq!(windows_to_notify(&[], 3), Vec::<u64>::new());",
        ],
    ),
    practice!(
        "gpui_g8e04_console_metrics",
        "g8e04",
        "Filter and summarize console telemetry logs",
        "Each entry is (level, message).",
        rules["Trim the query, then look for it anywhere in the message, ignoring ASCII letter case. An empty trimmed query matches every entry.", "Return (matched_count, alert_count), where alert_count counts matched entries whose level is \"ALERT\" or \"WARN\"."],
        example(
            "Search \" latency \" in WARN \"Latency spike\" and ALERT \"Latency threshold exceeded\".",
            "(2, 2)"
        ),
        "The alert count is a subset of the matching rows, not a second count over the entire log.",
        r##"fn filter_and_summarize(entries: &[(&str, &str)], query: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn filter_and_summarize(entries: &[(&str, &str)], query: &str) -> (usize, usize) {
    let needle = query.trim().to_ascii_lowercase();
    let mut matched = 0;
    let mut alerts = 0;
    for &(level, message) in entries {
        if needle.is_empty() || message.to_ascii_lowercase().contains(&needle) {
            matched += 1;
            if level == "ALERT" || level == "WARN" {
                alerts += 1;
            }
        }
    }
    (matched, alerts)
}
"##,
        [
            r##"let logs = [("INFO", "API online"), ("WARN", "Latency spike"), ("ALERT", "Latency threshold exceeded")]; assert_eq!(filter_and_summarize(&logs, " latency "), (2, 2));"##,
            r##"let logs = [("INFO", "Background queue steady"), ("WARN", "Storage retry")]; assert_eq!(filter_and_summarize(&logs, ""), (2, 1));"##,
            r##"let logs = [("ALERT", "Build failed")]; assert_eq!(filter_and_summarize(&logs, "queue"), (0, 0));"##,
            r##"let logs = [("INFO", "Queue online"), ("WARN", "Build failed")]; assert_eq!(filter_and_summarize(&logs, " QUEUE "), (1, 0));"##,
        ],
    ),
];
