//! Token glossary, color palette, and lesson source parser for Ghost-Type GPUI.
//!
//! `curriculum.rs` stores each lesson as a clean, `rustfmt`-formatted Rust
//! source string (`source: String`) with `/// @static` line annotations
//! and optional `/*@skip*/.../*@endskip*/` inline skip markers.
//! [`parse_lesson_source_with_glossary`] converts that source into [`LineSpec`]s with
//! automatic syntax highlighting, [`TokenDoc`] tooltips, and manually assigned
//! `auto_skip` regions.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;

#[allow(dead_code)]
pub mod palette {
    pub const BG_WINDOW: u32 = 0x0b0e14;
    pub const BG_CARD: u32 = 0x0f131b;
    pub const BG_BUTTON: u32 = 0x161b26;
    pub const BG_POPUP: u32 = 0x11151ee8;

    pub const BORDER_SUBTLE: u32 = 0x1e2430;
    pub const BORDER_BUTTON: u32 = 0x2a3242;

    pub const TEXT_TYPED: u32 = 0xe6edf3;
    pub const TEXT_MUTED: u32 = 0x9da7b3;
    pub const TEXT_DIM: u32 = 0x8b949e;
    pub const TEXT_FOOTER: u32 = 0x8b949e;
    pub const TEXT_LINE_NUM: u32 = 0x636d7a;
    pub const TEXT_GHOST: u32 = 0x6b7588;
    pub const TEXT_ERROR: u32 = 0xf43f5e;

    pub const ACCENT_CYAN: u32 = 0x22d3ee;
    pub const ACCENT_CYAN_SOFT: u32 = 0x22d3ee26;
    pub const ACCENT_CYAN_HOVER: u32 = 0x22d3ee1a;
    pub const ACCENT_PURPLE: u32 = 0xc084fc;
    pub const ACCENT_SKY: u32 = 0x38bdf8;
    pub const ACCENT_INDIGO: u32 = 0x818cf8;
    pub const ACCENT_EMERALD: u32 = 0x34d399;
    pub const ACCENT_EMERALD_SOFT: u32 = 0x34d39924;
    pub const ACCENT_AMBER: u32 = 0xfbbf24;
    pub const ACCENT_PINK: u32 = 0xf472b6;
}

/// Interactive documentation card attached to a syntax token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenDoc {
    pub badge: Cow<'static, str>,
    pub title: Cow<'static, str>,
    pub summary: Cow<'static, str>,
    pub accent: u32,
}

/// A single styled/annotated slice within a parsed source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenSpan {
    pub text: String,
    pub accent: Option<u32>,
    pub doc: Option<TokenDoc>,
    pub auto_skip: bool,
}

/// Classification of a lesson line for interactive typing and diff rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Unchanged inherited line or explicit `/// @static` — pre-filled, never typed, included in compile.
    Context,
    /// Typed target line — learner types this, included in compile.
    Added,
    /// Deleted vs. previous lesson — faded non-editable `-` strikethrough row, never typed, EXCLUDED from compile.
    Removed,
}

/// A parsed line of a lesson, classified as context, added (typed), or removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineSpec {
    pub spans: Vec<TokenSpan>,
    pub kind: LineKind,
}

impl LineSpec {
    pub fn is_static(&self) -> bool {
        self.kind != LineKind::Added
    }

    pub fn is_editable(&self) -> bool {
        self.kind == LineKind::Added
    }

    pub fn is_removed(&self) -> bool {
        self.kind == LineKind::Removed
    }
}

/// Opening inline marker for manually skippable regions in lesson source.
pub const SKIP_OPEN: &str = "/*@skip*/";

/// Closing inline marker for manually skippable regions in lesson source.
pub const SKIP_CLOSE: &str = "/*@endskip*/";

/// Documentation for string literals (`"..."`).
pub const DOC_STR_LITERAL: TokenDoc = TokenDoc {
    badge: Cow::Borrowed("STRING"),
    title: Cow::Borrowed("String Literal"),
    summary: Cow::Borrowed("A UTF-8 string slice literal (\"...\")."),
    accent: palette::ACCENT_EMERALD,
};

/// Documentation for 24-bit/32-bit hex color literals (`0x...`).
pub const DOC_HEX_SKIP: TokenDoc = TokenDoc {
    badge: Cow::Borrowed("COLOR"),
    title: Cow::Borrowed("Hex Color Literal"),
    summary: Cow::Borrowed("A hex color literal (RRGGBB or RRGGBBAA)."),
    accent: palette::ACCENT_AMBER,
};

const fn doc(
    badge: &'static str,
    title: &'static str,
    summary: &'static str,
    accent: u32,
) -> TokenDoc {
    TokenDoc {
        badge: Cow::Borrowed(badge),
        title: Cow::Borrowed(title),
        summary: Cow::Borrowed(summary),
        accent,
    }
}

/// Looks up interactive documentation and highlight color for a Rust or GPUI token.
///
/// Supports:
/// - Rust keywords and std types (`use`, `struct`, `impl`, `fn`, `Vec`, `Duration`, ...)
/// - GPUI core types and traits (`Context`, `Render`, `RenderOnce`, `Entity`, `Window`, ...)
/// - GPUI functions and macros (`div`, `rgb`, `canvas`, `actions!`, `#[derive(IntoElement)]`, ...)
/// - Context/window method pairs (`cx.listener`, `cx.notify`, `window.paint_path`, ...)
/// - Fluent builder methods (`.flex`, `.flex_col`, `.bg`, `.on_mouse_down`, `.occlude`, ...)
pub fn lookup_doc(token: &str) -> Option<(u32, TokenDoc)> {
    let entry = match token {
        // -------------------------------------------------------------------
        // Rust Keywords & Core Language
        // -------------------------------------------------------------------
        "use" => doc(
            "IMPORT",
            "use",
            "Brings types, traits, and element builders into scope so you can reference them directly.",
            palette::ACCENT_PURPLE,
        ),
        "pub" => doc(
            "KEYWORD",
            "pub",
            "Makes a struct, field, function, or module visible outside its current module.",
            palette::ACCENT_PURPLE,
        ),
        "struct" => doc(
            "KEYWORD",
            "struct",
            "Defines a custom data type grouping named fields together.",
            palette::ACCENT_PURPLE,
        ),
        "enum" => doc(
            "KEYWORD",
            "enum",
            "Defines a sum type whose variants represent distinct states or message kinds.",
            palette::ACCENT_PURPLE,
        ),
        "impl" => doc(
            "KEYWORD",
            "impl",
            "Starts an implementation block to attach methods or traits onto a Rust struct or enum.",
            palette::ACCENT_PURPLE,
        ),
        "for" => doc(
            "KEYWORD",
            "for",
            "Connects a trait (like Render or RenderOnce) to the concrete type implementing it.",
            palette::ACCENT_PURPLE,
        ),
        "fn" => doc(
            "KEYWORD",
            "fn",
            "Declares a function or method in Rust.",
            palette::ACCENT_PURPLE,
        ),
        "main" => doc(
            "ENTRY POINT",
            "fn main()",
            "The Rust binary entry point—boots the GPUI application and opens the WildAtlas window.",
            palette::ACCENT_CYAN,
        ),
        "gpui_platform" => doc(
            "CRATE",
            "gpui_platform",
            "Provides the platform-native GPUI application runner (Wayland/X11 on Linux, Cocoa on macOS, Direct2D on Windows).",
            palette::ACCENT_CYAN,
        ),
        "application" => doc(
            "GPUI",
            "application()",
            "Constructs a native GPUI Application instance ready to start its event loop with .run(...).",
            palette::ACCENT_CYAN,
        ),
        ".run" => doc(
            "GPUI",
            ".run(|cx: &mut App| ...)",
            "Starts the native OS event loop and invokes your setup closure once the GPUI App context is ready.",
            palette::ACCENT_SKY,
        ),
        ".unwrap" => doc(
            "RUST",
            ".unwrap()",
            "Extracts the Ok value from a Result (or panics on Err)—commonly used when opening the root window in main().",
            palette::ACCENT_AMBER,
        ),
        ".clone" => doc(
            "RUST",
            ".clone()",
            "Creates a duplicate of a value (for GPUI handles like Entity<T> or SharedString, cloning is a cheap reference-count bump).",
            palette::ACCENT_SKY,
        ),
        ".len" => doc(
            "RUST",
            ".len()",
            "Returns the number of items in a Vec, slice, or string.",
            palette::ACCENT_SKY,
        ),
        ".map" => doc(
            "ITERATOR",
            ".map(|item| ...)",
            "Transforms each element of an iterator or Option into a new value (often a GPUI element).",
            palette::ACCENT_SKY,
        ),
        ".push" => doc(
            "COLLECTION",
            ".push(value)",
            "Appends a new item to the end of a Vec or String.",
            palette::ACCENT_SKY,
        ),
        ".into" => doc(
            "TRAIT",
            ".into()",
            "Converts a value into the target type using Rust's Into trait (e.g., &str -> SharedString).",
            palette::ACCENT_SKY,
        ),
        ".detach" => doc(
            "ASYNC",
            ".detach()",
            "Lets a spawned GPUI Task continue running in the background instead of cancelling when dropped.",
            palette::ACCENT_AMBER,
        ),
        "vec!" => doc(
            "MACRO",
            "vec![...]",
            "Constructs a heap-allocated Vec<T> containing the listed elements.",
            palette::ACCENT_PURPLE,
        ),
        "let" => doc(
            "KEYWORD",
            "let",
            "Binds a local variable name to a value—immutable by default in Rust.",
            palette::ACCENT_PURPLE,
        ),
        "mut" => doc(
            "KEYWORD",
            "mut",
            "Marks a binding or reference as mutable so its value can be updated.",
            palette::ACCENT_PURPLE,
        ),
        "if" => doc(
            "KEYWORD",
            "if",
            "Branches execution; in Rust, if/else is an expression that returns a value.",
            palette::ACCENT_PURPLE,
        ),
        "else" => doc(
            "KEYWORD",
            "else",
            "Fallback branch of an if expression—must return the same type as the if branch.",
            palette::ACCENT_PURPLE,
        ),
        "match" => doc(
            "KEYWORD",
            "match",
            "Exhaustive pattern matching over enums, Options, Results, or values.",
            palette::ACCENT_PURPLE,
        ),
        "loop" => doc(
            "KEYWORD",
            "loop",
            "Runs repeatedly until explicitly broken out of (e.g. when a WeakEntity is dropped).",
            palette::ACCENT_PURPLE,
        ),
        "while" => doc(
            "KEYWORD",
            "while",
            "Repeats a block as long as a condition evaluates to true.",
            palette::ACCENT_PURPLE,
        ),
        "return" => doc(
            "KEYWORD",
            "return",
            "Exits the current function early with a value.",
            palette::ACCENT_PURPLE,
        ),
        "async" => doc(
            "KEYWORD",
            "async",
            "Creates an asynchronous future block that suspends at .await points without blocking the UI.",
            palette::ACCENT_PURPLE,
        ),
        "move" => doc(
            "KEYWORD",
            "move",
            "Forces a closure or async block to take ownership of captured variables.",
            palette::ACCENT_PURPLE,
        ),
        "await" | ".await" => doc(
            "KEYWORD",
            ".await",
            "Suspends the async task without blocking the UI thread until the future completes.",
            palette::ACCENT_PURPLE,
        ),
        "self" => doc(
            "PARAM",
            "self",
            "Reference to the current struct or view instance inside a method.",
            palette::ACCENT_SKY,
        ),
        "Self" => doc(
            "TYPE",
            "Self",
            "Alias for the concrete type inside an impl block (e.g. Context<Self>).",
            palette::ACCENT_SKY,
        ),
        "const" => doc(
            "KEYWORD",
            "const",
            "Declares a compile-time constant value.",
            palette::ACCENT_PURPLE,
        ),
        "type" => doc(
            "KEYWORD",
            "type",
            "Defines a type alias or associated type inside a trait implementation.",
            palette::ACCENT_PURPLE,
        ),
        "trait" => doc(
            "KEYWORD",
            "trait",
            "Defines shared behavior that types can implement.",
            palette::ACCENT_PURPLE,
        ),
        "where" => doc(
            "KEYWORD",
            "where",
            "Adds trait bounds to generic type parameters.",
            palette::ACCENT_PURPLE,
        ),
        "in" => doc(
            "KEYWORD",
            "in",
            "Iterates over elements of a collection or range in a for loop.",
            palette::ACCENT_PURPLE,
        ),
        "as" => doc(
            "KEYWORD",
            "as",
            "Performs primitive numeric casts (e.g. usize as f32) or renames imports.",
            palette::ACCENT_PURPLE,
        ),
        "true" | "false" => doc(
            "LITERAL",
            "bool",
            "Boolean literal value (true or false).",
            palette::ACCENT_AMBER,
        ),

        // -------------------------------------------------------------------
        // Standard Library Types
        // -------------------------------------------------------------------
        "Vec" => doc(
            "STD",
            "Vec<T>",
            "Growable heap-allocated list in Rust's standard library.",
            palette::ACCENT_SKY,
        ),
        "Option" | "Some" | "None" => doc(
            "STD",
            "Option<T>",
            "Represents an optional value: either Some(value) or None, replacing null.",
            palette::ACCENT_SKY,
        ),
        "Result" | "Ok" | "Err" => doc(
            "STD",
            "Result<T, E>",
            "Represents either success (Ok) or failure (Err) for fallible operations.",
            palette::ACCENT_SKY,
        ),
        "String" | "str" => doc(
            "STD",
            "String / str",
            "UTF-8 text types: String is owned and growable; &str is a borrowed slice.",
            palette::ACCENT_SKY,
        ),
        "Duration" => doc(
            "STD",
            "Duration",
            "Standard library time span used for async timers, animations, and debouncing.",
            palette::ACCENT_SKY,
        ),
        "Arc" => doc(
            "STD",
            "Arc<T>",
            "Thread-safe reference-counted pointer for sharing immutable data across tasks.",
            palette::ACCENT_SKY,
        ),
        "HashMap" | "HashSet" => doc(
            "STD",
            "HashMap / HashSet",
            "Hash-based lookup table or set in std::collections.",
            palette::ACCENT_SKY,
        ),

        // -------------------------------------------------------------------
        // GPUI Core Types, Traits & Contexts
        // -------------------------------------------------------------------
        "prelude::*" => doc(
            "IMPORT",
            "prelude::*",
            "Imports GPUI's extension traits (ParentElement, Styled, InteractiveElement) for .flex(), .child(), etc.",
            palette::ACCENT_INDIGO,
        ),
        "Context" => doc(
            "CONTEXT",
            "Context<Self>",
            "View-scoped handle used to spawn tasks, attach listeners, emit events, and call cx.notify().",
            palette::ACCENT_SKY,
        ),
        "App" => doc(
            "CONTEXT",
            "App",
            "Root GPUI application context owning entities, globals, windows, and the foreground executor.",
            palette::ACCENT_SKY,
        ),
        "IntoElement" => doc(
            "TRAIT",
            "IntoElement",
            "Converts a component or builder into a GPUI element tree that can be laid out and painted.",
            palette::ACCENT_INDIGO,
        ),
        "Render" => doc(
            "TRAIT",
            "Render",
            "GPUI's core reactive view trait. Implementing Render turns any struct into a live UI view.",
            palette::ACCENT_PURPLE,
        ),
        "RenderOnce" => doc(
            "TRAIT",
            "RenderOnce",
            "Stateless component trait—consumes self once per frame to build reusable UI widgets.",
            palette::ACCENT_PURPLE,
        ),
        "Global" => doc(
            "TRAIT",
            "Global",
            "Marker trait for app-wide singletons stored on App and read via cx.global::<T>().",
            palette::ACCENT_INDIGO,
        ),
        "Window" => doc(
            "WINDOW",
            "Window",
            "Represents the OS window hosting this view—used for focus, bounds, painting, and animation frames.",
            palette::ACCENT_SKY,
        ),
        "WindowOptions" => doc(
            "WINDOW",
            "WindowOptions",
            "Configuration struct passed to cx.open_window() for bounds, titlebar, and window appearance.",
            palette::ACCENT_SKY,
        ),
        "WindowBounds" => doc(
            "WINDOW",
            "WindowBounds",
            "Specifies initial window placement and size (Windowed, Maximized, or Fullscreen).",
            palette::ACCENT_SKY,
        ),
        "WindowBackgroundAppearance" => doc(
            "WINDOW",
            "WindowBackgroundAppearance",
            "Controls native OS window translucency (Opaque, Transparent, or Blurred).",
            palette::ACCENT_SKY,
        ),
        "TitlebarOptions" => doc(
            "WINDOW",
            "TitlebarOptions",
            "Customizes native titlebar visibility, traffic-light offsets, and client-side decorations.",
            palette::ACCENT_SKY,
        ),
        "Entity" => doc(
            "HANDLE",
            "Entity<T>",
            "Strong handle to a GPUI-managed state object, used to read, update, or subscribe to it.",
            palette::ACCENT_SKY,
        ),
        "WeakEntity" => doc(
            "MEMORY",
            "WeakEntity<T>",
            "Non-owning handle to a view; .update() safely fails if the view was closed, preventing leaks.",
            palette::ACCENT_INDIGO,
        ),
        "AnyView" => doc(
            "HANDLE",
            "AnyView",
            "Type-erased handle to any Render entity, useful for dynamic tabs, panels, or routes.",
            palette::ACCENT_SKY,
        ),
        "FocusHandle" => doc(
            "FOCUS",
            "FocusHandle",
            "Tracks keyboard focus for a view so keystrokes, Tab navigation, and actions route to it.",
            palette::ACCENT_CYAN,
        ),
        "Focusable" => doc(
            "TRAIT",
            "Focusable",
            "Exposes a view's FocusHandle to GPUI's focus traversal and action dispatch system.",
            palette::ACCENT_PURPLE,
        ),
        "EventEmitter" => doc(
            "TRAIT",
            "EventEmitter<T>",
            "Declares that an Entity can emit typed events to subscribed parent or sibling views.",
            palette::ACCENT_PURPLE,
        ),
        "Subscription" => doc(
            "RAII",
            "Subscription",
            "RAII guard—dropping it unsubscribes automatically, so store it in a Vec<Subscription>.",
            palette::ACCENT_INDIGO,
        ),
        "PathBuilder" => doc(
            "GPU",
            "PathBuilder",
            "Builds smooth vector paths (lines, arcs, waves) painted directly on the GPU.",
            palette::ACCENT_AMBER,
        ),
        "Element" => doc(
            "TRAIT",
            "Element",
            "Low-level GPUI trait with request_layout, prepaint, and paint hooks for custom primitives.",
            palette::ACCENT_PURPLE,
        ),
        "LayoutId" => doc(
            "LAYOUT",
            "LayoutId",
            "Opaque handle returned by window.request_layout() representing a node in Taffy's flex tree.",
            palette::ACCENT_INDIGO,
        ),
        "GlobalElementId" => doc(
            "ELEMENT",
            "GlobalElementId",
            "Unique per-element identity across frames, used for stateful element storage and hitboxes.",
            palette::ACCENT_INDIGO,
        ),
        "InspectorElementId" => doc(
            "ELEMENT",
            "InspectorElementId",
            "Optional element identifier used by GPUI's live UI inspector.",
            palette::ACCENT_INDIGO,
        ),
        "Bounds" => doc(
            "GEOMETRY",
            "Bounds<Pixels>",
            "Axis-aligned rectangle (origin + size) computed during layout for painting and hit-testing.",
            palette::ACCENT_SKY,
        ),
        "Pixels" | "px" => doc(
            "GEOMETRY",
            "Pixels / px()",
            "Logical pixel unit in GPUI—scaled automatically by the display's DPI factor.",
            palette::ACCENT_AMBER,
        ),
        "Task" => doc(
            "ASYNC",
            "Task<T>",
            "Handle to a spawned async future; dropping a Task cancels it unless .detach() is called.",
            palette::ACCENT_INDIGO,
        ),
        "Timer" => doc(
            "ASYNC",
            "Timer",
            "Async timer future (Timer::after) that resolves after a Duration without blocking the UI.",
            palette::ACCENT_SKY,
        ),
        "SharedString" => doc(
            "TEXT",
            "SharedString",
            "Cheaply cloneable string (static &str or Arc<str>) used across GPUI elements and labels.",
            palette::ACCENT_SKY,
        ),
        "MouseButton" => doc(
            "ENUM",
            "MouseButton",
            "Identifies mouse buttons (Left, Right, Middle) in pointer event handlers.",
            palette::ACCENT_INDIGO,
        ),
        "MouseDownEvent" | "KeyDownEvent" | "DragMoveEvent" => doc(
            "EVENT",
            "Input Event",
            "Typed input event payload passed to .on_mouse_down(), .on_key_down(), or drag handlers.",
            palette::ACCENT_PINK,
        ),
        "EntityInputHandler" => doc(
            "INPUT",
            "EntityInputHandler",
            "IME & text-input trait enabling native OS composition, selection, and text replacement.",
            palette::ACCENT_PURPLE,
        ),
        "PaintQuad" | "quad" | "fill" | "outline" => doc(
            "GPU",
            "PaintQuad",
            "Low-level GPU quad primitive (fill, border, corner radii) submitted via window.paint_quad().",
            palette::ACCENT_AMBER,
        ),
        "FontWeight" => doc(
            "TEXT",
            "FontWeight",
            "Controls typeface weight (NORMAL, MEDIUM, SEMIBOLD, BOLD) on text elements.",
            palette::ACCENT_AMBER,
        ),
        "TestAppContext" | "VisualTestContext" => doc(
            "TEST",
            "TestAppContext",
            "Headless GPUI test harness injected into #[gpui::test] functions for deterministic UI tests.",
            palette::ACCENT_EMERALD,
        ),
        "accesskit" => doc(
            "A11Y",
            "accesskit",
            "Cross-platform accessibility tree integration exposing roles, labels, and actions to screen readers.",
            palette::ACCENT_EMERALD,
        ),

        // -------------------------------------------------------------------
        // GPUI Element Builders, Functions & Macros
        // -------------------------------------------------------------------
        "div" => doc(
            "ELEMENT",
            "div()",
            "Creates a flexbox container element—GPUI's primary building block for layout, styling, and events.",
            palette::ACCENT_CYAN,
        ),
        "rgb" => doc(
            "COLOR",
            "rgb(0xRRGGBB)",
            "Converts a 24-bit hex color literal into an opaque GPUI Rgba color value.",
            palette::ACCENT_AMBER,
        ),
        "rgba" => doc(
            "COLOR",
            "rgba(0xRRGGBBAA)",
            "Converts a 32-bit hex color literal with alpha channel into a GPUI Rgba color.",
            palette::ACCENT_AMBER,
        ),
        "hsla" => doc(
            "COLOR",
            "hsla(h, s, l, a)",
            "Constructs a color in hue-saturation-lightness-alpha space for smooth theming.",
            palette::ACCENT_AMBER,
        ),
        "canvas" => doc(
            "GPU",
            "canvas(...)",
            "Escapes Flexbox boxes to run custom layout + raw GPU painting closures.",
            palette::ACCENT_CYAN,
        ),
        "deferred" => doc(
            "OVERLAY",
            "deferred(...)",
            "Renders an element after the rest of the tree so modals, dropdowns, and tooltips float on top.",
            palette::ACCENT_CYAN,
        ),
        "uniform_list" => doc(
            "SCALE",
            "uniform_list(...)",
            "Virtualized list that only lays out and paints visible rows—handles 10k+ items at 120fps.",
            palette::ACCENT_CYAN,
        ),
        "svg" => doc(
            "MEDIA",
            "svg()",
            "Loads and rasterizes a vector SVG asset with crisp scaling and tinting.",
            palette::ACCENT_CYAN,
        ),
        "img" => doc(
            "MEDIA",
            "img(...)",
            "Renders a bitmap image (PNG, JPEG, WebP) from an embedded asset, file path, or URL.",
            palette::ACCENT_CYAN,
        ),
        "spring" | "Spring" | "Animation" => doc(
            "MOTION",
            "spring / Animation",
            "Physics-based spring or timed animation curve driving smooth 120fps element transitions.",
            palette::ACCENT_PINK,
        ),
        "actions!" => doc(
            "MACRO",
            "actions!(...)",
            "Declares zero-sized unit structs that represent keyboard-bindable GPUI actions.",
            palette::ACCENT_PURPLE,
        ),
        "#[derive(IntoElement)]" => doc(
            "MACRO",
            "#[derive(IntoElement)]",
            "Generates the IntoElement boilerplate for any struct implementing RenderOnce.",
            palette::ACCENT_PURPLE,
        ),
        "#[gpui::test]" => doc(
            "TEST",
            "#[gpui::test]",
            "Attribute macro that boots a headless TestAppContext to run fast, deterministic GPUI UI tests.",
            palette::ACCENT_EMERALD,
        ),
        "#[derive(Clone)]" | "#[derive(Debug)]" => doc(
            "MACRO",
            "#[derive(...)]",
            "Automatically implements standard Rust traits like Clone or Debug for a struct or enum.",
            palette::ACCENT_PURPLE,
        ),
        "background_spawn" | "cx.background_spawn" => doc(
            "ASYNC",
            "cx.background_spawn(...)",
            "Offloads CPU-heavy or blocking disk I/O work onto GPUI's background thread pool.",
            palette::ACCENT_CYAN,
        ),

        // -------------------------------------------------------------------
        // Context & Window Methods
        // -------------------------------------------------------------------
        "cx.listener" => doc(
            "HANDLER",
            "cx.listener(...)",
            "Binds a closure with (&mut Self, &Event, &mut Window, &mut Context<Self>) to mutate view state.",
            palette::ACCENT_CYAN,
        ),
        "cx.notify" => doc(
            "REACTIVE",
            "cx.notify()",
            "Marks this Entity dirty so GPUI re-renders the UI on the next frame.",
            palette::ACCENT_EMERALD,
        ),
        "cx.global" => doc(
            "STATE",
            "cx.global::<T>()",
            "Reads an immutable reference to a Global singleton from the App context.",
            palette::ACCENT_SKY,
        ),
        "cx.set_global" | "cx.update_global" => doc(
            "STATE",
            "cx.set_global / update_global",
            "Initializes or mutates an app-wide Global singleton and notifies observers.",
            palette::ACCENT_SKY,
        ),
        "cx.spawn" => doc(
            "ASYNC",
            "cx.spawn(...)",
            "Launches an async task on GPUI's foreground executor without blocking the 120fps UI thread.",
            palette::ACCENT_CYAN,
        ),
        "cx.subscribe" => doc(
            "EVENTS",
            "cx.subscribe(...)",
            "Listens for events emitted by another Entity; returns a Subscription that must be stored.",
            palette::ACCENT_CYAN,
        ),
        "cx.observe" => doc(
            "REACTIVE",
            "cx.observe(...)",
            "Reacts whenever another Entity calls cx.notify(), keeping dependent views in sync.",
            palette::ACCENT_CYAN,
        ),
        "cx.emit" => doc(
            "EVENTS",
            "cx.emit(...)",
            "Broadcasts an event from the current entity to all active subscribers.",
            palette::ACCENT_PINK,
        ),
        "cx.new" => doc(
            "ENTITY",
            "cx.new(...)",
            "Allocates a new Entity<T> inside GPUI's entity store and returns its strong handle.",
            palette::ACCENT_SKY,
        ),
        "cx.entity" => doc(
            "ENTITY",
            "cx.entity()",
            "Returns a strong Entity<Self> handle to the current view.",
            palette::ACCENT_SKY,
        ),
        "cx.focus_handle" => doc(
            "FOCUS",
            "cx.focus_handle()",
            "Creates a new FocusHandle owned by this view for keyboard routing.",
            palette::ACCENT_CYAN,
        ),
        "cx.open_window" => doc(
            "WINDOW",
            "cx.open_window(...)",
            "Opens a new native OS window with the given WindowOptions and root view builder.",
            palette::ACCENT_SKY,
        ),
        "window.paint_path" => doc(
            "GPU",
            "window.paint_path(...)",
            "Submits a built vector path and color to GPUI's GPU renderer.",
            palette::ACCENT_PINK,
        ),
        "window.paint_quad" => doc(
            "GPU",
            "window.paint_quad(...)",
            "Draws a filled or outlined rounded quad directly on the GPU during prepaint/paint.",
            palette::ACCENT_PINK,
        ),
        "window.request_animation_frame" => doc(
            "FRAME",
            "window.request_animation_frame()",
            "Schedules a repaint on the very next monitor refresh for 120fps motion.",
            palette::ACCENT_EMERALD,
        ),
        "window.focus" => doc(
            "FOCUS",
            "window.focus(&handle, cx)",
            "Moves keyboard focus to the given FocusHandle inside this window.",
            palette::ACCENT_CYAN,
        ),
        "window.bounds" => doc(
            "WINDOW",
            "window.bounds()",
            "Returns the current OS window bounds in logical Pixels.",
            palette::ACCENT_SKY,
        ),

        // -------------------------------------------------------------------
        // Fluent Element Builder Methods (.method)
        // -------------------------------------------------------------------
        ".flex" => doc(
            "LAYOUT",
            ".flex()",
            "Enables CSS-like Flexbox layout on this container so children align and stretch automatically.",
            palette::ACCENT_EMERALD,
        ),
        ".flex_col" => doc(
            "LAYOUT",
            ".flex_col()",
            "Stacks children vertically from top to bottom.",
            palette::ACCENT_EMERALD,
        ),
        ".flex_row" => doc(
            "LAYOUT",
            ".flex_row()",
            "Arranges children horizontally from left to right.",
            palette::ACCENT_EMERALD,
        ),
        ".flex_1" => doc(
            "LAYOUT",
            ".flex_1()",
            "Allows this child to grow and shrink to fill remaining space in its flex container.",
            palette::ACCENT_EMERALD,
        ),
        ".flex_shrink_0" => doc(
            "LAYOUT",
            ".flex_shrink_0()",
            "Prevents this child from shrinking below its intrinsic or explicit size.",
            palette::ACCENT_EMERALD,
        ),
        ".items_center" => doc(
            "LAYOUT",
            ".items_center()",
            "Centers children along the cross axis of the flex container.",
            palette::ACCENT_EMERALD,
        ),
        ".justify_center" => doc(
            "LAYOUT",
            ".justify_center()",
            "Centers children along the main axis of the flex container.",
            palette::ACCENT_EMERALD,
        ),
        ".justify_between" => doc(
            "LAYOUT",
            ".justify_between()",
            "Distributes children with equal space between them, pinning first and last to the edges.",
            palette::ACCENT_EMERALD,
        ),
        ".gap_1" | ".gap_2" | ".gap_3" | ".gap_4" => doc(
            "SPACING",
            ".gap_N()",
            "Adds consistent spacing between adjacent flex children (gap_3 = 12px).",
            palette::ACCENT_EMERALD,
        ),
        ".size_full" => doc(
            "SIZING",
            ".size_full()",
            "Sets width and height to 100% of the parent bounds.",
            palette::ACCENT_EMERALD,
        ),
        ".w_full" | ".h_full" | ".w" | ".h" => doc(
            "SIZING",
            ".w() / .h()",
            "Sets explicit or percentage width/height on an element.",
            palette::ACCENT_EMERALD,
        ),
        ".p_2" | ".p_3" | ".p_4" | ".p_6" | ".px_2" | ".px_3" | ".px_4" | ".py_1" | ".py_2" => doc(
            "SPACING",
            ".p_N() / .px_N() / .py_N()",
            "Adds inner padding (p_4 = 16px, p_6 = 24px) around the element's content.",
            palette::ACCENT_EMERALD,
        ),
        ".bg" => doc(
            "STYLE",
            ".bg(color)",
            "Paints a solid background fill using a color via rgb(...) or rgba(...).",
            palette::ACCENT_AMBER,
        ),
        ".text_color" => doc(
            "STYLE",
            ".text_color(color)",
            "Sets the foreground text color inherited by text children.",
            palette::ACCENT_AMBER,
        ),
        ".text_xs" | ".text_sm" | ".text_base" | ".text_lg" | ".text_xl" => doc(
            "TEXT",
            ".text_size()",
            "Sets the font size using GPUI's typographic scale.",
            palette::ACCENT_AMBER,
        ),
        ".font_weight" => doc(
            "TEXT",
            ".font_weight(...)",
            "Sets the typeface weight (e.g. FontWeight::SEMIBOLD) for child text.",
            palette::ACCENT_AMBER,
        ),
        ".border_1" | ".border_2" | ".border_b_1" | ".border_r_1" => doc(
            "STYLE",
            ".border_1()",
            "Draws a crisp 1px (or 2px) border around the element's edges.",
            palette::ACCENT_AMBER,
        ),
        ".border_color" => doc(
            "STYLE",
            ".border_color(...)",
            "Sets the stroke color of the element's border.",
            palette::ACCENT_AMBER,
        ),
        ".rounded_sm" | ".rounded_md" | ".rounded_lg" | ".rounded_full" => doc(
            "STYLE",
            ".rounded_md()",
            "Applies corner rounding (rounded_md = 6px, rounded_full = pill) to the element.",
            palette::ACCENT_AMBER,
        ),
        ".shadow_sm" | ".shadow_md" | ".shadow_lg" => doc(
            "STYLE",
            ".shadow_md()",
            "Adds an elevated GPU drop shadow behind cards, popovers, and modals.",
            palette::ACCENT_AMBER,
        ),
        ".cursor_pointer" => doc(
            "INTERACTION",
            ".cursor_pointer()",
            "Switches the mouse cursor to a pointing hand on hover.",
            palette::ACCENT_CYAN,
        ),
        ".hover" => doc(
            "STYLE",
            ".hover(|s| ...)",
            "Applies conditional styles when the mouse pointer hovers over this element.",
            palette::ACCENT_CYAN,
        ),
        ".on_mouse_down" => doc(
            "EVENT",
            ".on_mouse_down(...)",
            "Fires a callback when a mouse button is pressed on this element.",
            palette::ACCENT_PINK,
        ),
        ".on_click" => doc(
            "EVENT",
            ".on_click(...)",
            "Fires a callback on a complete mouse click (press + release) on a stateful element.",
            palette::ACCENT_PINK,
        ),
        ".on_hover" => doc(
            "EVENT",
            ".on_hover(...)",
            "Fires a callback with hovered: bool whenever the pointer enters or leaves this element.",
            palette::ACCENT_PINK,
        ),
        ".on_key_down" => doc(
            "EVENT",
            ".on_key_down(...)",
            "Handles raw keyboard events when this element or a descendant holds focus.",
            palette::ACCENT_PINK,
        ),
        ".on_action" => doc(
            "EVENT",
            ".on_action(...)",
            "Handles a dispatched action when this element or a child is focused.",
            palette::ACCENT_PINK,
        ),
        ".on_drag" | "on_drag" => doc(
            "DND",
            ".on_drag(...)",
            "Starts a GPUI drag operation with a typed payload and custom drag-preview builder.",
            palette::ACCENT_PINK,
        ),
        ".on_drop" | "on_drop" => doc(
            "DND",
            ".on_drop(...)",
            "Accepts a matching typed drag payload (or ExternalPaths from the OS) when released.",
            palette::ACCENT_PINK,
        ),
        ".drag_over" | "drag_over" => doc(
            "DND",
            ".drag_over::<T>(...)",
            "Styles a drop target dynamically while a matching drag payload hovers over it.",
            palette::ACCENT_CYAN,
        ),
        ".track_focus" => doc(
            "FOCUS",
            ".track_focus(&self.focus)",
            "Attaches a FocusHandle to a div so GPUI knows which element owns keyboard focus.",
            palette::ACCENT_CYAN,
        ),
        ".focusable" => doc(
            "A11Y",
            ".focusable()",
            "Marks an element as keyboard-focusable without manually managing a FocusHandle.",
            palette::ACCENT_EMERALD,
        ),
        ".tab_stop" | "tab_stop" => doc(
            "A11Y",
            ".tab_stop(bool)",
            "Controls whether this element can be reached by pressing the Tab key.",
            palette::ACCENT_EMERALD,
        ),
        ".tab_index" | "tab_index" => doc(
            "A11Y",
            ".tab_index(isize)",
            "Sets the explicit keyboard Tab traversal order among sibling focusable elements.",
            palette::ACCENT_EMERALD,
        ),
        ".id" => doc(
            "ELEMENT",
            ".id(...)",
            "Assigns a stable ElementId so GPUI can persist scroll state, clicks, and animations.",
            palette::ACCENT_INDIGO,
        ),
        ".child" => doc(
            "TREE",
            ".child(...)",
            "Appends a single child element, text string, or component into this container.",
            palette::ACCENT_PINK,
        ),
        ".children" => doc(
            "TREE",
            ".children(...)",
            "Appends an iterator of child elements (e.g. items.iter().map(...)) into this container.",
            palette::ACCENT_PINK,
        ),
        ".when" | ".when_some" => doc(
            "TREE",
            ".when(cond, |el| ...)",
            "Conditionally transforms an element builder without breaking the fluent method chain.",
            palette::ACCENT_INDIGO,
        ),
        ".absolute" => doc(
            "LAYOUT",
            ".absolute()",
            "Positions an element relative to its parent bounds, independent of normal flex flow.",
            palette::ACCENT_EMERALD,
        ),
        ".relative" => doc(
            "LAYOUT",
            ".relative()",
            "Establishes a positioning anchor for .absolute() child elements.",
            palette::ACCENT_EMERALD,
        ),
        ".inset_0" => doc(
            "LAYOUT",
            ".inset_0()",
            "Pins top, right, bottom, and left to 0px—ideal for full-window modal backdrops.",
            palette::ACCENT_EMERALD,
        ),
        ".occlude" => doc(
            "INPUT",
            ".occlude()",
            "Blocks mouse hover and clicks from passing through this overlay to elements underneath.",
            palette::ACCENT_PINK,
        ),
        ".overflow_hidden" | "overflow_hidden" => doc(
            "LAYOUT",
            ".overflow_hidden()",
            "Clips any child content that extends outside this container's bounds.",
            palette::ACCENT_EMERALD,
        ),
        ".overflow_y_scroll" | "overflow_y_scroll" => doc(
            "SCROLL",
            ".overflow_y_scroll()",
            "Enables vertical scrolling inside a bounded container (often paired with ScrollHandle).",
            palette::ACCENT_EMERALD,
        ),
        ".overflow_x_scroll" | "overflow_x_scroll" => doc(
            "SCROLL",
            ".overflow_x_scroll()",
            "Enables horizontal scrolling inside a bounded container.",
            palette::ACCENT_EMERALD,
        ),
        ".with_animation" => doc(
            "MOTION",
            ".with_animation(...)",
            "Attaches a stateful animation curve that interpolates element styles over time.",
            palette::ACCENT_PINK,
        ),
        ".into_any_element" => doc(
            "ELEMENT",
            ".into_any_element()",
            "Type-erases a concrete element into AnyElement for heterogeneous branches.",
            palette::ACCENT_INDIGO,
        ),

        // -------------------------------------------------------------------
        // Chapters 2–7 Advanced GPUI APIs
        // -------------------------------------------------------------------
        "anchored" => doc(
            "OVERLAY",
            "anchored()",
            "Positions a floating popover or context menu relative to an anchor point without overflowing the window.",
            palette::ACCENT_CYAN,
        ),
        ".on_aux_click" | "on_aux_click" => doc(
            "EVENT",
            ".on_aux_click(...)",
            "Fires a callback on secondary/auxiliary mouse clicks (right-click or middle-click).",
            palette::ACCENT_PINK,
        ),
        ".on_mouse_down_out" | "on_mouse_down_out" => doc(
            "EVENT",
            ".on_mouse_down_out(...)",
            "Fires when the user clicks outside this element—ideal for dismissing popovers and menus.",
            palette::ACCENT_PINK,
        ),
        ".tooltip" | "tooltip" => doc(
            "OVERLAY",
            ".tooltip(...)",
            "Attaches a deferred hover tooltip rendered automatically after a short pointer dwell.",
            palette::ACCENT_CYAN,
        ),
        ".hoverable_tooltip" | "hoverable_tooltip" => doc(
            "OVERLAY",
            ".hoverable_tooltip(...)",
            "Attaches an interactive tooltip that stays open when the pointer moves onto the tooltip itself.",
            palette::ACCENT_CYAN,
        ),
        "ScrollHandle" => doc(
            "SCROLL",
            "ScrollHandle",
            "Imperative handle to read scroll offsets, scroll to an item index, or track viewport bounds.",
            palette::ACCENT_SKY,
        ),
        "list" => doc(
            "SCALE",
            "list(state, render_item)",
            "Virtualized variable-height list backed by ListState—only measures and paints visible rows.",
            palette::ACCENT_CYAN,
        ),
        "ListState" => doc(
            "SCALE",
            "ListState",
            "Retained scroll and item-height state for variable-height virtualized list() views.",
            palette::ACCENT_SKY,
        ),
        ".container_query" | "container_query" => doc(
            "LAYOUT",
            ".container_query(...)",
            "Adapts layout or styling based on the parent container's measured width rather than the whole window.",
            palette::ACCENT_EMERALD,
        ),
        ".grid" | "grid" => doc(
            "LAYOUT",
            ".grid()",
            "Switches a div from Flexbox to CSS Grid layout for 2D rows and columns.",
            palette::ACCENT_EMERALD,
        ),
        ".grid_cols" | "grid_cols" => doc(
            "LAYOUT",
            ".grid_cols(n)",
            "Defines n equal-width columns in a .grid() container.",
            palette::ACCENT_EMERALD,
        ),
        ".col_span" | "col_span" => doc(
            "LAYOUT",
            ".col_span(n)",
            "Makes a grid child span across n columns.",
            palette::ACCENT_EMERALD,
        ),
        "ShapedLine" => doc(
            "TEXT",
            "ShapedLine",
            "Pre-shaped line of glyphs with metrics, ready for fast GPU text painting and hit-testing.",
            palette::ACCENT_SKY,
        ),
        "ClipboardItem" => doc(
            "CLIPBOARD",
            "ClipboardItem",
            "Structured payload (plain text or rich metadata) written to or read from the OS clipboard.",
            palette::ACCENT_SKY,
        ),
        "cx.write_to_clipboard" | ".write_to_clipboard" | "write_to_clipboard" => doc(
            "CLIPBOARD",
            "cx.write_to_clipboard(...)",
            "Copies a ClipboardItem onto the system clipboard.",
            palette::ACCENT_CYAN,
        ),
        "StyledText" => doc(
            "TEXT",
            "StyledText",
            "Rich text element supporting inline highlight spans (syntax, search matches, bold/color runs).",
            palette::ACCENT_SKY,
        ),
        "InteractiveText" => doc(
            "TEXT",
            "InteractiveText",
            "Wraps StyledText with clickable byte-range links and hover cursor feedback.",
            palette::ACCENT_CYAN,
        ),
        "TextLayout" => doc(
            "TEXT",
            "TextLayout",
            "Measured text layout handle exposing character index <-> pixel position mapping.",
            palette::ACCENT_SKY,
        ),
        ".on_scroll" | "on_scroll" | "on_scroll_wheel" => doc(
            "EVENT",
            ".on_scroll(...)",
            "Handles mouse wheel or trackpad scroll deltas for custom zoom, pan, or canvas navigation.",
            palette::ACCENT_PINK,
        ),
        "ScrollEvent" | "ScrollWheelEvent" => doc(
            "EVENT",
            "ScrollEvent",
            "Scroll delta payload (pixels or lines + modifiers) delivered to scroll handlers.",
            palette::ACCENT_PINK,
        ),
        "ExternalPaths" => doc(
            "DND",
            "ExternalPaths",
            "OS file-drop payload containing the list of filesystem PathBufs dragged from Finder/Explorer.",
            palette::ACCENT_SKY,
        ),
        "cx.prompt_for_paths" | ".prompt_for_paths" | "prompt_for_paths" => doc(
            "OS",
            "cx.prompt_for_paths(...)",
            "Opens the native OS file-picker dialog asynchronously and returns selected paths.",
            palette::ACCENT_CYAN,
        ),
        "CursorStyle" => doc(
            "INTERACTION",
            "CursorStyle",
            "Selects the OS pointer shape (Arrow, PointingHand, ResizeColumn, IBeam, Grab).",
            palette::ACCENT_INDIGO,
        ),
        "SpringConfig" => doc(
            "MOTION",
            "SpringConfig",
            "Configures spring stiffness, damping, and mass for natural physics-based UI motion.",
            palette::ACCENT_SKY,
        ),
        "SpringAnimation" => doc(
            "MOTION",
            "SpringAnimation",
            "Evaluates damped harmonic spring physics frame-by-frame toward a target value.",
            palette::ACCENT_PINK,
        ),
        ".with_spring" | "with_spring" => doc(
            "MOTION",
            ".with_spring(...)",
            "Animates an element using a spring physics curve instead of a fixed-duration easing curve.",
            palette::ACCENT_PINK,
        ),
        "cx.reduce_motion" | "window.reduce_motion" | ".reduce_motion" | "reduce_motion" => doc(
            "A11Y",
            "reduce_motion()",
            "Checks the OS reduced-motion accessibility preference so animations can snap cleanly.",
            palette::ACCENT_EMERALD,
        ),
        "request_layout" | "window.request_layout" => doc(
            "ELEMENT",
            "fn request_layout(...)",
            "Element lifecycle phase 1: registers a Taffy layout node and returns its LayoutId.",
            palette::ACCENT_PURPLE,
        ),
        "prepaint" => doc(
            "ELEMENT",
            "fn prepaint(...)",
            "Element lifecycle phase 2: receives computed Bounds<Pixels> and registers hitboxes/shapes.",
            palette::ACCENT_PURPLE,
        ),
        "paint" => doc(
            "ELEMENT",
            "fn paint(...)",
            "Element lifecycle phase 3: submits quads, paths, and text to GPUI's GPU command list.",
            palette::ACCENT_PURPLE,
        ),
        "window.with_element_state" | "with_element_state" => doc(
            "ELEMENT",
            "window.with_element_state(...)",
            "Reads or initializes per-GlobalElementId retained state across frames inside a custom Element.",
            palette::ACCENT_CYAN,
        ),
        "SystemNotification" => doc(
            "OS",
            "SystemNotification",
            "Sends a native desktop notification banner through the OS notification center.",
            palette::ACCENT_SKY,
        ),
        "window.with_content_mask" | "with_content_mask" => doc(
            "GPU",
            "window.with_content_mask(...)",
            "Clips all GPU paint commands inside a closure to a rectangular ContentMask.",
            palette::ACCENT_AMBER,
        ),
        "LeakDetectorSnapshot" => doc(
            "TEST",
            "LeakDetectorSnapshot",
            "Captures live entity/window counts under GPUI_LEAK_DETECTION to assert zero leaks on close.",
            palette::ACCENT_EMERALD,
        ),
        "ObjectFit" => doc(
            "MEDIA",
            "ObjectFit",
            "Controls how an img() scales inside its box (Contain, Cover, Fill, ScaleDown).",
            palette::ACCENT_INDIGO,
        ),
        "ImageCache" => doc(
            "MEDIA",
            "ImageCache",
            "Caches decoded image textures across renders to avoid re-decoding bitmaps every frame.",
            palette::ACCENT_SKY,
        ),
        ".group" | "group" => doc(
            "STYLE",
            ".group(name)",
            "Marks a parent container as a named hover group so children can react via .group_hover().",
            palette::ACCENT_CYAN,
        ),
        ".group_hover" | "group_hover" => doc(
            "STYLE",
            ".group_hover(name, |s| ...)",
            "Applies styles to a child element whenever its named .group() ancestor is hovered.",
            palette::ACCENT_CYAN,
        ),

        // -------------------------------------------------------------------
        // WildAtlas Domain Types (shared across Chapters 1–4)
        // -------------------------------------------------------------------
        "Specimen" => doc(
            "STRUCT",
            "Specimen",
            "Data model representing a single flora or fauna entry in your WildAtlas field journal.",
            palette::ACCENT_SKY,
        ),
        "WildAtlas" => doc(
            "STRUCT",
            "WildAtlas",
            "Your flagship Flora & Fauna field guide view, holding specimens, active biome, and focus state.",
            palette::ACCENT_SKY,
        ),
        _ => return None,
    };

    Some((entry.accent, entry))
}

fn plain_span(text: String) -> TokenSpan {
    TokenSpan {
        text,
        accent: None,
        doc: None,
        auto_skip: false,
    }
}

fn doc_span(text: String, accent: u32, doc: TokenDoc) -> TokenSpan {
    TokenSpan {
        text,
        accent: Some(accent),
        doc: Some(doc),
        auto_skip: false,
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub fn lookup_doc_with_extra(
    token: &str,
    extra: &HashMap<String, TokenDoc>,
) -> Option<(u32, TokenDoc)> {
    if let Some(d) = extra.get(token) {
        return Some((d.accent, d.clone()));
    }
    lookup_doc(token)
}

/// Parses an annotated source string into [`LineSpec`]s using built-in docs.
#[cfg(test)]
pub fn parse_lesson_source(source: &str) -> Vec<LineSpec> {
    let empty = HashMap::new();
    parse_lesson_source_with_glossary(source, &empty)
}

/// Strips `/// @static` line prefixes and `/*@skip*/` / `/*@endskip*/` inline markers
/// from each line, returning the exact per-line vector without losing trailing blank lines
/// or `/// @static` spacers on join/re-split.
pub fn strip_source_annotations_lines(source: &str) -> Vec<String> {
    let mut in_skip = false;
    source
        .lines()
        .map(|raw_line| {
            let trimmed = raw_line.trim_start();
            let (is_static, code) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
                let stripped = rest.strip_prefix(' ').unwrap_or(rest);
                (true, stripped)
            } else {
                (false, raw_line)
            };
            let (clean, _) = strip_skip_markers(code, &mut in_skip);
            if is_static && clean.trim().is_empty() {
                String::new()
            } else {
                clean
            }
        })
        .collect()
}

/// Strips `/// @static` line prefixes and `/*@skip*/` / `/*@endskip*/` inline markers
/// to produce the clean, compilable Rust source that the learner sees and runs.
pub fn strip_source_annotations(source: &str) -> String {
    strip_source_annotations_lines(source).join("\n")
}

/// Parses an annotated source string into [`LineSpec`]s, merging course-specific glossary docs
/// over the built-in Rust/GPUI glossary.
pub fn parse_lesson_source_with_glossary(
    source: &str,
    extra: &HashMap<String, TokenDoc>,
) -> Vec<LineSpec> {
    let mut in_skip = false;
    source
        .lines()
        .map(|l| parse_line(l, extra, &mut in_skip))
        .collect()
}

fn strip_skip_markers(line: &str, in_skip: &mut bool) -> (String, Vec<std::ops::Range<usize>>) {
    let mut clean = String::with_capacity(line.len());
    let mut ranges = Vec::new();
    let mut current_start: Option<usize> = if *in_skip { Some(0) } else { None };
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with(SKIP_OPEN) {
            if !*in_skip {
                *in_skip = true;
                current_start = Some(clean.len());
            }
            i += SKIP_OPEN.len();
        } else if rest.starts_with(SKIP_CLOSE) {
            if *in_skip {
                if let Some(start) = current_start.take()
                    && clean.len() > start
                {
                    ranges.push(start..clean.len());
                }
                *in_skip = false;
            }
            i += SKIP_CLOSE.len();
        } else if let Some(ch) = rest.chars().next() {
            clean.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    if *in_skip
        && let Some(start) = current_start
        && clean.len() > start
    {
        ranges.push(start..clean.len());
    }

    (clean, ranges)
}

fn apply_skip_ranges(
    spans: Vec<TokenSpan>,
    skip_ranges: &[std::ops::Range<usize>],
) -> Vec<TokenSpan> {
    if skip_ranges.is_empty() {
        return spans;
    }

    let mut out = Vec::with_capacity(spans.len());
    let mut offset = 0usize;

    for span in spans {
        let span_start = offset;
        let span_end = offset + span.text.len();
        offset = span_end;

        let mut cuts = Vec::new();
        for r in skip_ranges {
            if r.start > span_start
                && r.start < span_end
                && span.text.is_char_boundary(r.start - span_start)
            {
                cuts.push(r.start);
            }
            if r.end > span_start
                && r.end < span_end
                && span.text.is_char_boundary(r.end - span_start)
            {
                cuts.push(r.end);
            }
        }
        cuts.sort_unstable();
        cuts.dedup();

        if cuts.is_empty() {
            let skipped = skip_ranges
                .iter()
                .any(|r| r.start <= span_start && span_start < r.end);
            out.push(TokenSpan {
                auto_skip: skipped,
                ..span
            });
        } else {
            let mut prev = span_start;
            for cut in cuts.into_iter().chain(std::iter::once(span_end)) {
                if cut > prev {
                    let skipped = skip_ranges.iter().any(|r| r.start <= prev && prev < r.end);
                    out.push(TokenSpan {
                        text: span.text[(prev - span_start)..(cut - span_start)].to_string(),
                        accent: span.accent,
                        doc: span.doc.clone(),
                        auto_skip: skipped,
                    });
                    prev = cut;
                }
            }
        }
    }

    out
}

fn parse_line(raw_line: &str, extra: &HashMap<String, TokenDoc>, in_skip: &mut bool) -> LineSpec {
    let trimmed = raw_line.trim_start();
    let (is_static, code) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
        let stripped = rest.strip_prefix(' ').unwrap_or(rest);
        (true, stripped)
    } else {
        (false, raw_line)
    };

    let (clean_code, skip_ranges) = strip_skip_markers(code, in_skip);

    if is_static && clean_code.trim().is_empty() {
        return LineSpec {
            spans: Vec::new(),
            kind: LineKind::Context,
        };
    }

    let spans = tokenize_rust_line(&clean_code, extra);
    let spans = if is_static {
        spans
    } else {
        apply_skip_ranges(spans, &skip_ranges)
    };

    LineSpec {
        spans,
        kind: if is_static {
            LineKind::Context
        } else {
            LineKind::Added
        },
    }
}

pub fn tokenize_rust_line(line: &str, extra: &HashMap<String, TokenDoc>) -> Vec<TokenSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut spans = Vec::new();

    while i < len {
        // 1. Whitespace (including leading indentation) -> plain
        if bytes[i].is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            spans.push(plain_span(line[start..i].to_string()));
            continue;
        }

        // 2. Line comments `//...` -> plain
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            spans.push(plain_span(line[i..].to_string()));
            break;
        }

        // 2b. Char literals `'a'`, `'\''`, `'"'`, `'\u{...}'` -> plain (distinguished from lifetimes `'a` / `'static`)
        if bytes[i] == b'\'' && i + 1 < len {
            let start = i;
            let mut j = i + 1;
            let is_char_lit = if bytes[j] == b'\\' && j + 1 < len {
                j += 2;
                while j < len && bytes[j] != b'\'' && j - start <= 12 {
                    j += 1;
                }
                j < len && bytes[j] == b'\''
            } else if bytes[j] != b'\'' {
                let ch_len = line[j..].chars().next().map_or(1, char::len_utf8);
                j += ch_len;
                j < len && bytes[j] == b'\''
            } else {
                false
            };
            if is_char_lit {
                i = j + 1;
                spans.push(plain_span(line[start..i].to_string()));
                continue;
            }
        }

        // 3. String literals `"..."` -> highlighted, not auto-skipped unless manually marked
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            spans.push(TokenSpan {
                text: line[start..i].to_string(),
                accent: Some(DOC_STR_LITERAL.accent),
                doc: Some(DOC_STR_LITERAL),
                auto_skip: false,
            });
            continue;
        }

        // 4. Attributes `#[...]` -> lookup_doc
        if bytes[i] == b'#' && i + 1 < len && bytes[i + 1] == b'[' {
            let start = i;
            let mut depth = 0usize;
            while i < len {
                if bytes[i] == b'[' {
                    depth += 1;
                } else if bytes[i] == b']' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                }
                i += 1;
            }
            let text = line[start..i].to_string();
            if let Some((accent, doc)) = lookup_doc_with_extra(&text, extra) {
                spans.push(doc_span(text, accent, doc));
            } else {
                spans.push(plain_span(text));
            }
            continue;
        }

        // 5. Hex literals `0x...` / `0X...` -> highlighted, not auto-skipped unless manually marked
        if bytes[i] == b'0'
            && i + 1 < len
            && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
            && i + 2 < len
            && (bytes[i + 2].is_ascii_hexdigit() || bytes[i + 2] == b'_')
        {
            let start = i;
            i += 2;
            while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                i += 1;
            }
            spans.push(TokenSpan {
                text: line[start..i].to_string(),
                accent: Some(DOC_HEX_SKIP.accent),
                doc: Some(DOC_HEX_SKIP),
                auto_skip: false,
            });
            continue;
        }

        // 6. Numeric literals -> plain
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
            }
            spans.push(plain_span(line[start..i].to_string()));
            continue;
        }

        // 7. `.method` (dot followed by identifier) -> lookup_doc
        if bytes[i] == b'.' && i + 1 < len && is_ident_start(bytes[i + 1]) {
            let start = i;
            i += 1;
            while i < len && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let dot_ident = &line[start..i];
            if let Some((accent, doc)) = lookup_doc_with_extra(dot_ident, extra) {
                spans.push(doc_span(dot_ident.to_string(), accent, doc));
            } else {
                spans.push(plain_span(".".to_string()));
                let ident = &dot_ident[1..];
                if let Some((accent, doc)) = lookup_doc_with_extra(ident, extra) {
                    spans.push(doc_span(ident.to_string(), accent, doc));
                } else {
                    spans.push(plain_span(ident.to_string()));
                }
            }
            continue;
        }

        // 8. Identifiers, `cx.method` / `window.method`, `actions!`, `prelude::*`
        if is_ident_start(bytes[i]) {
            let start = i;
            while i < len && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let ident = &line[start..i];

            // Check `ident.method` (e.g. `cx.listener`, `window.paint_path`)
            if i + 1 < len && bytes[i] == b'.' && is_ident_start(bytes[i + 1]) {
                let mut j = i + 1;
                while j < len && is_ident_cont(bytes[j]) {
                    j += 1;
                }
                let compound = &line[start..j];
                if let Some((accent, doc)) = lookup_doc_with_extra(compound, extra) {
                    spans.push(doc_span(compound.to_string(), accent, doc));
                    i = j;
                    continue;
                }
            }

            // Check `prelude::*`
            if ident == "prelude" && line[i..].starts_with("::*") {
                let end = i + 3;
                let compound = &line[start..end];
                if let Some((accent, doc)) = lookup_doc_with_extra(compound, extra) {
                    spans.push(doc_span(compound.to_string(), accent, doc));
                    i = end;
                    continue;
                }
            }

            // Check macro `ident!` (e.g. `actions!`)
            if i < len && bytes[i] == b'!' {
                let macro_tok = &line[start..=i];
                if let Some((accent, doc)) = lookup_doc_with_extra(macro_tok, extra) {
                    spans.push(doc_span(macro_tok.to_string(), accent, doc));
                    i += 1;
                    continue;
                }
            }

            if let Some((accent, doc)) = lookup_doc_with_extra(ident, extra) {
                spans.push(doc_span(ident.to_string(), accent, doc));
            } else {
                spans.push(plain_span(ident.to_string()));
            }
            continue;
        }

        // 9. Punctuation / delimiters -> plain
        let start = i;
        while i < len {
            let b = bytes[i];
            if b == b'.' && i + 1 < len && bytes[i + 1] == b'.' {
                i += 2;
                if i < len && bytes[i] == b'=' {
                    i += 1;
                }
                continue;
            }
            if b.is_ascii_whitespace()
                || b == b'"'
                || (b == b'\'' && i > start)
                || b.is_ascii_digit()
                || is_ident_start(b)
                || (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
                || (b == b'#' && i + 1 < len && bytes[i + 1] == b'[')
                || (b == b'.' && i + 1 < len && is_ident_start(bytes[i + 1]))
            {
                break;
            }
            // Advance by full UTF-8 char
            let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
            i += ch_len;
        }
        spans.push(plain_span(line[start..i].to_string()));
    }

    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reconstruct(lines: &[LineSpec]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.text.as_str()).collect::<String>())
            .collect()
    }

    #[test]
    fn parses_static_lines_and_spacers() {
        let src = "/// @static use gpui::{div, prelude::*, rgb};\n/// @static\nstruct WildAtlas;";
        let parsed = parse_lesson_source(src);
        assert_eq!(parsed.len(), 3);

        assert!(parsed[0].is_static());
        assert_eq!(parsed[0].kind, LineKind::Context);
        assert_eq!(
            reconstruct(&parsed[0..1])[0],
            "use gpui::{div, prelude::*, rgb};"
        );
        assert!(
            parsed[0]
                .spans
                .iter()
                .any(|s| s.text == "use" && s.doc.is_some())
        );
        assert!(
            parsed[0]
                .spans
                .iter()
                .any(|s| s.text == "prelude::*" && s.doc.is_some())
        );

        assert!(parsed[1].is_static());
        assert_eq!(parsed[1].kind, LineKind::Context);
        assert!(parsed[1].spans.is_empty());

        assert!(!parsed[2].is_static());
        assert!(parsed[2].is_editable());
        assert_eq!(parsed[2].kind, LineKind::Added);
        assert_eq!(reconstruct(&parsed[2..3])[0], "struct WildAtlas;");
    }

    #[test]
    fn tokenizes_builder_chain_strings_and_hex() {
        let src = r#"    div().flex().bg(rgb(0x0b0e14)).child("WildAtlas")"#;
        let parsed = parse_lesson_source(src);
        assert_eq!(reconstruct(&parsed)[0], src);

        let spans = &parsed[0].spans;
        assert_eq!(spans[0], plain_span("    ".to_string()));
        assert!(spans.iter().any(|s| s.text == "div" && s.doc.is_some()));
        assert!(spans.iter().any(|s| s.text == ".flex" && s.doc.is_some()));
        assert!(spans.iter().any(|s| s.text == ".bg" && s.doc.is_some()));
        assert!(spans.iter().any(|s| s.text == "rgb" && s.doc.is_some()));
        assert!(
            spans
                .iter()
                .any(|s| s.text == "0x0b0e14" && !s.auto_skip && s.doc.is_some())
        );
        assert!(spans.iter().any(|s| s.text == ".child" && s.doc.is_some()));
        assert!(
            spans
                .iter()
                .any(|s| s.text == "\"WildAtlas\"" && !s.auto_skip && s.doc.is_some())
        );
    }

    #[test]
    fn manual_skip_markers_work_for_any_span_and_multiline() {
        let src = concat!(
            "    div().bg(/*@skip*/rgb(0x0b0e14)/*@endskip*/).child(\"/*@skip*/HELIO/*@endskip*/-OS\")\n",
            "    /*@skip*/let a = 1;\n",
            "    let b = 2;/*@endskip*/"
        );
        let parsed = parse_lesson_source(src);
        assert_eq!(
            reconstruct(&parsed),
            vec![
                r#"    div().bg(rgb(0x0b0e14)).child("HELIO-OS")"#,
                "    let a = 1;",
                "    let b = 2;",
            ]
        );
        assert_eq!(
            strip_source_annotations(src),
            reconstruct(&parsed).join("\n")
        );

        let line0 = &parsed[0].spans;
        assert!(line0.iter().any(|s| s.text == "div" && !s.auto_skip));
        assert!(
            line0
                .iter()
                .any(|s| s.text == "rgb" && s.auto_skip && s.doc.is_some())
        );
        assert!(
            line0
                .iter()
                .any(|s| s.text == "0x0b0e14" && s.auto_skip && s.doc.is_some())
        );
        assert!(
            line0
                .iter()
                .any(|s| s.text == "HELIO" && s.auto_skip && s.doc == Some(DOC_STR_LITERAL))
        );
        assert!(
            line0
                .iter()
                .any(|s| s.text == "-OS\"" && !s.auto_skip && s.doc == Some(DOC_STR_LITERAL))
        );

        // Multiline skip covers `let a = 1;` and `    let b = 2;`
        assert!(
            parsed[1]
                .spans
                .iter()
                .any(|s| s.text == "let" && s.auto_skip)
        );
        assert!(parsed[2].spans.iter().all(|s| s.auto_skip));
    }

    #[test]
    fn tokenizes_attributes_macros_and_cx_methods() {
        let src = "#[derive(IntoElement)]\nactions!(atlas, [NextSpecimen]);\ncx.listener(|this, _, _, cx| cx.notify())";
        let parsed = parse_lesson_source(src);
        assert_eq!(
            reconstruct(&parsed),
            vec![
                "#[derive(IntoElement)]",
                "actions!(atlas, [NextSpecimen]);",
                "cx.listener(|this, _, _, cx| cx.notify())",
            ]
        );
        assert!(parsed[0].spans[0].doc.is_some());
        assert!(parsed[1].spans[0].text == "actions!" && parsed[1].spans[0].doc.is_some());
        assert!(parsed[2].spans[0].text == "cx.listener" && parsed[2].spans[0].doc.is_some());
        assert!(
            parsed[2]
                .spans
                .iter()
                .any(|s| s.text == "cx.notify" && s.doc.is_some())
        );
    }

    #[test]
    fn covers_all_chapters_1_to_7_glossary_tokens() {
        let required = [
            "anchored",
            "on_aux_click",
            "on_mouse_down_out",
            "tooltip",
            "hoverable_tooltip",
            "ScrollHandle",
            "overflow_y_scroll",
            "overflow_x_scroll",
            "overflow_hidden",
            "list",
            "ListState",
            "container_query",
            "grid",
            "grid_cols",
            "col_span",
            "EntityInputHandler",
            "ShapedLine",
            "ClipboardItem",
            "write_to_clipboard",
            "StyledText",
            "InteractiveText",
            "TextLayout",
            "on_scroll",
            "ScrollEvent",
            "ExternalPaths",
            "prompt_for_paths",
            "on_drag",
            "on_drop",
            "drag_over",
            "CursorStyle",
            "SpringConfig",
            "SpringAnimation",
            "with_spring",
            "reduce_motion",
            "Element",
            "request_layout",
            "prepaint",
            "paint",
            "with_element_state",
            "SystemNotification",
            "tab_stop",
            "tab_index",
            "with_content_mask",
            "TestAppContext",
            "LeakDetectorSnapshot",
            "ObjectFit",
            "ImageCache",
            "group",
            "group_hover",
            ".rounded_md",
            ".p_4",
            ".p_3",
            ".border_1",
            ".gap_2",
            ".gap_3",
            ".w",
            ".detach",
            ".clone",
            "gpui_platform",
            "application",
            ".run",
        ];

        for tok in required {
            assert!(
                lookup_doc(tok).is_some(),
                "missing glossary entry for {tok}"
            );
        }
    }

    #[test]
    fn all_lessons_round_trip_cleanly() {
        for course in crate::courses::bundled_courses() {
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    let parsed =
                        parse_lesson_source_with_glossary(&lesson.source, &course.glossary);
                    assert!(!parsed.is_empty(), "empty parsed source for {}", lesson.id);
                    let expected: Vec<String> = strip_source_annotations(&lesson.source)
                        .lines()
                        .map(String::from)
                        .collect();
                    assert_eq!(
                        reconstruct(&parsed),
                        expected,
                        "round-trip mismatch in {} ({})",
                        lesson.id,
                        course.slug
                    );
                }
            }
        }
    }
}
