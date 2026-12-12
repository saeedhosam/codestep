//! Authored transfer exercises for Rust Book chapters 5 through 10.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static CORE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_c5e01_challenge_badge",
        "rb_c5e01",
        "Build a check-in badge",
        "A check-in badge needs a traveler name and a lane. Define `Badge` with `name: String` and `lane: u8`.",
        rules["Implement `badge(name: String) -> Badge` using the supplied name unchanged and lane `1`."],
        example(
            "badge(\"Mina\".into())",
            "Badge { name: \"Mina\", lane: 1 }"
        ),
        "Start with the struct definition, then build an instance in the function. When a field and a variable share a name, try field init shorthand.",
        r##"// Define the named-field Badge above this function.
fn badge(name: String) -> Badge {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct Badge {
    name: String,
    lane: u8,
}

fn badge(name: String) -> Badge {
    Badge { name, lane: 1 }
}
"##,
        [
            r##"let b = badge(String::from("Mina")); assert_eq!((b.name, b.lane), (String::from("Mina"), 1));"##,
            r##"let b = badge(String::new()); assert_eq!((b.name, b.lane), (String::new(), 1));"##,
            r##"let b = badge(String::from("Ali")); assert_eq!((b.name, b.lane), (String::from("Ali"), 1));"##,
            r##"let mut b = badge(String::from("Kai")); b.lane = 2; assert_eq!((b.name, b.lane), (String::from("Kai"), 2));"##,
        ],
    ),
    practice!(
        "rb_c5e01_tuple_and_unit_challenge_dimensions",
        "rb_c5e01_tuple_and_unit",
        "Distinguish dimensions from a marker",
        "A layout tool rotates a panel. Define tuple struct `Dimensions(u32, u32)` in width-then-height order and a fieldless `Ready` marker.",
        rules["Return a tuple `(Dimensions, Ready)` with the swapped dimensions first and the marker second."],
        example("orient(Dimensions(3, 8))", "(Dimensions(8, 3), Ready)"),
        "Tuple struct fields use zero-based indices like `.0` and `.1`, and a unit-like struct has no fields or parentheses.",
        r##"// Define Dimensions and Ready above this function.
fn orient(input: Dimensions) -> (Dimensions, Ready) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct Dimensions(u32, u32);
struct Ready;

fn orient(input: Dimensions) -> (Dimensions, Ready) {
    (Dimensions(input.1, input.0), Ready)
}
"##,
        [
            "let (Dimensions(w, h), Ready) = orient(Dimensions(3, 8)); assert_eq!((w, h), (8, 3));",
            "let (Dimensions(w, h), _) = orient(Dimensions(0, 1)); assert_eq!((w, h), (1, 0));",
            "let (Dimensions(w, h), _) = orient(Dimensions(4, 4)); assert_eq!((w, h), (4, 4));",
            "let (swapped, _) = orient(Dimensions(12, 5)); assert_eq!((swapped.0, swapped.1), (5, 12));",
        ],
    ),
    practice!(
        "rb_c5e02_challenge_canvas_area",
        "rb_c5e02",
        "Measure a canvas from one record",
        "A caller needs to measure the same canvas more than once. Define `Canvas` with `width: u32` and `height: u32`.",
        rules["Implement `area` using the borrowed canvas. Multiply its width by its height.", "The product fits in u32."],
        example(
            "Canvas with width 3 and height 7",
            "Two calls to area both return 21."
        ),
        "Read the borrowed struct's named fields with dot notation so the caller keeps ownership of the Canvas.",
        r##"// Define Canvas above this function.
fn area(canvas: &Canvas) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct Canvas {
    width: u32,
    height: u32,
}

fn area(canvas: &Canvas) -> u32 {
    canvas.width * canvas.height
}
"##,
        [
            "let canvas = Canvas { width: 3, height: 7 }; assert_eq!((area(&canvas), area(&canvas)), (21, 21));",
            "assert_eq!(area(&Canvas { width: 0, height: 5 }), 0);",
            "assert_eq!(area(&Canvas { width: 8, height: 6 }), 48);",
            "assert_eq!(area(&Canvas { width: 1, height: 15 }), 15);",
        ],
    ),
    practice!(
        "rb_c5e03_challenge_locker",
        "rb_c5e03",
        "Give a locker its own operations",
        "Model a storage locker with `used: u32` slots out of a `limit: u32`.",
        rules["Define `Locker::new(limit: u32) -> Self` to start empty at the supplied limit. `remaining(&self) -> u32` returns capacity minus used slots.", "Assume used never exceeds limit."],
        example("Locker::new(5)", "0 used, 5 remaining"),
        "Which operation needs a locker that already exists? Put both in one `impl Locker`, with `&self` on the method that reads the current fields.",
        r##"impl Locker {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"struct Locker {
    used: u32,
    limit: u32,
}

impl Locker {
    fn new(limit: u32) -> Self {
        Self { used: 0, limit }
    }

    fn remaining(&self) -> u32 {
        self.limit - self.used
    }
}
"##,
        [
            "let locker = Locker::new(5); assert_eq!((locker.used, locker.remaining()), (0, 5));",
            "let locker = Locker { used: 3, limit: 8 }; assert_eq!((locker.remaining(), locker.used), (5, 3));",
            "assert_eq!(Locker { used: 6, limit: 6 }.remaining(), 0);",
            "assert_eq!(Locker::new(0).remaining(), 0);",
        ],
    ),
    practice!(
        "rb_c6e01_challenge_stop_mode",
        "rb_c6e01",
        "Model two types of stop",
        "Define Stop with variants Metro(u8) and Shuttle(String).",
        rules["Implement metro_stop to construct the Metro variant from the supplied stop number."],
        example("metro_stop(12)", "Stop::Metro(12)"),
        "The enum type and the variant are joined by double colons.",
        r##"// Define the Stop enum above this function.
fn metro_stop(number: u8) -> Stop {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"enum Stop {
    Metro(u8),
    Shuttle(String),
}

fn metro_stop(number: u8) -> Stop {
    Stop::Metro(number)
}
"##,
        [
            "assert!(matches!(metro_stop(12), Stop::Metro(12)));",
            "assert!(matches!(metro_stop(0), Stop::Metro(0)));",
            "assert!(matches!(metro_stop(255), Stop::Metro(255)));",
            r##"match Stop::Shuttle(String::from("West")) {
    Stop::Shuttle(name) => assert_eq!(name, "West"),
    Stop::Metro(_) => panic!("expected Shuttle"),
}"##,
        ],
    ),
    practice!(
        "rb_c6e01_messages_challenge_sensor_events",
        "rb_c6e01_messages",
        "Give events the data they need",
        "Define Event with variants Idle, Reading(i32), and Move { x: i32, y: i32 }.",
        rules["Implement move_by to construct the Move variant from x and y."],
        example("move_by(4, 1)", "Event::Move { x: 4, y: 1 }"),
        "Use the named fields in the Move variant so the caller can tell its coordinates apart.",
        r##"// Define the Event enum above this function.
fn move_by(x: i32, y: i32) -> Event {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"enum Event {
    Idle,
    Reading(i32),
    Move { x: i32, y: i32 },
}

fn move_by(x: i32, y: i32) -> Event {
    Event::Move { x, y }
}
"##,
        [
            "assert!(matches!(move_by(4, 1), Event::Move { x: 4, y: 1 }));",
            "assert!(matches!(move_by(-3, 0), Event::Move { x: -3, y: 0 }));",
            "assert!(matches!(Event::Idle, Event::Idle));",
            "assert!(matches!(Event::Reading(7), Event::Reading(7)));",
        ],
    ),
    practice!(
        "rb_c6e01_option_challenge_spare_slot",
        "rb_c6e01_option",
        "Represent a missing locker slot",
        "Implement spare so zero free places returns None, and any non-zero count returns that count wrapped in Some.",
        example("spare(3)", "Some(3)"),
        "The return type is Option<u8>; absence is None, not Some(0).",
        r##"fn spare(free: u8) -> Option<u8> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn spare(free: u8) -> Option<u8> {
    if free == 0 {
        None
    } else {
        Some(free)
    }
}
"##,
        [
            "assert_eq!(spare(3), Some(3));",
            "assert_eq!(spare(0), None);",
            "assert_eq!(spare(1), Some(1));",
            "assert_eq!(spare(255), Some(255));",
        ],
    ),
    practice!(
        "rb_c6e02_challenge_point_value",
        "rb_c6e02",
        "Assign points from an event",
        "Define Event with Idle, Pickup(u16), and Delivery(u16).",
        rules["Return zero for `Idle`, the payload for `Pickup`, and twice the payload for `Delivery`.", "A doubled `u16` need not fit in `u16`; return points as `u32`."],
        example("points(Event::Pickup(14))", "14"),
        "Try a `match` with one arm per event. Widen the bound payload before multiplying, not after.",
        r##"// Define the Event enum above this function.
fn points(event: Event) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"enum Event {
    Idle,
    Pickup(u16),
    Delivery(u16),
}

fn points(event: Event) -> u32 {
    match event {
        Event::Idle => 0,
        Event::Pickup(n) => u32::from(n),
        Event::Delivery(n) => u32::from(n) * 2,
    }
}
"##,
        [
            "assert_eq!(points(Event::Pickup(14)), 14);",
            "assert_eq!(points(Event::Idle), 0);",
            "assert_eq!(points(Event::Delivery(0)), 0);",
            "assert_eq!(points(Event::Delivery(40_000)), 80_000);",
        ],
    ),
    practice!(
        "rb_c6e02_option_challenge_top_up",
        "rb_c6e02_option",
        "Preserve absence while topping up",
        "Add `2` to a present reading. If there was no reading, preserve its absence.",
        rules["Test inputs leave room for the addition."],
        example("top_up(Some(40))", "Some(42)"),
        "Try `match`: the `Some(n)` arm can access the reading. Can the `None` arm report a number without inventing data?",
        r##"fn top_up(input: Option<i32>) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn top_up(input: Option<i32>) -> Option<i32> {
    match input {
        Some(n) => Some(n + 2),
        None => None,
    }
}
"##,
        [
            "assert_eq!(top_up(Some(40)), Some(42));",
            "assert_eq!(top_up(None), None);",
            "assert_eq!(top_up(Some(0)), Some(2));",
            "assert_eq!(top_up(Some(-3)), Some(-1));",
        ],
    ),
    practice!(
        "rb_c6e02_fallback_challenge_fallback_band",
        "rb_c6e02_fallback",
        "Match special codes before a fallback",
        "Return \"pending\" for code `0`, \"ready\" for `1`, or \"unknown\" for any other `u8`.",
        example("state(0)", "\"pending\""),
        "Try writing the two specific `match` arms first. A wildcard arm can cover every remaining code.",
        r##"fn state(code: u8) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn state(code: u8) -> &'static str {
    match code {
        0 => "pending",
        1 => "ready",
        _ => "unknown",
    }
}
"##,
        [
            r##"assert_eq!(state(0), "pending");"##,
            r##"assert_eq!(state(1), "ready");"##,
            r##"assert_eq!(state(7), "unknown");"##,
            r##"assert_eq!(state(255), "unknown");"##,
        ],
    ),
    practice!(
        "rb_c6e03_challenge_apply_bonus",
        "rb_c6e03",
        "Use one pattern without a full match",
        "Return the base score plus its bonus when one was awarded. With no bonus, return the base unchanged.",
        rules["Negative bonuses are allowed, and results fit in i32."],
        example("total(1, Some(8))", "9"),
        "Try `if let` to bind the one variant that needs work. Decide what result the function should return when that pattern does not match.",
        r##"fn total(base: i32, bonus: Option<i32>) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn total(mut base: i32, bonus: Option<i32>) -> i32 {
    if let Some(n) = bonus {
        base += n;
    }
    base
}
"##,
        [
            "assert_eq!(total(1, Some(8)), 9);",
            "assert_eq!(total(7, None), 7);",
            "assert_eq!(total(5, Some(-2)), 3);",
            "assert_eq!(total(-4, Some(0)), -4);",
        ],
    ),
    practice!(
        "rb_c6e03_else_challenge_charge_or_default",
        "rb_c6e03_else",
        "Give the unmatched case its own behavior",
        "Return a recorded charge when one exists. Use the default charge only when the record is missing.",
        rules["A recorded Some(0) counts as present."],
        example("charge(Some(5), 3)", "5"),
        "Try `if let … else` as an expression. Which branch can read the actual charge, and which already has a fallback value?",
        r##"fn charge(recorded: Option<u32>, default: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn charge(recorded: Option<u32>, default: u32) -> u32 {
    if let Some(n) = recorded {
        n
    } else {
        default
    }
}
"##,
        [
            "assert_eq!(charge(Some(5), 3), 5);",
            "assert_eq!(charge(None, 21), 21);",
            "assert_eq!(charge(Some(0), 19), 0);",
            "assert_eq!(charge(None, 0), 0);",
        ],
    ),
    practice!(
        "rb_c6e04_challenge_add_pair",
        "rb_c6e04",
        "Use let-else to keep a successful path flat",
        "Combine two sensor readings. When both exist, return their sum in `Some`; if either is missing, return `None`.",
        rules["The sum of two present readings fits in `u32`."],
        example("sum_pair(Some(0), Some(3))", "Some(3)"),
        "Try `let … else` to handle a missing sensor before doing arithmetic. You can inspect each input separately, or destructure both together.",
        r##"fn sum_pair(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn sum_pair(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    let (Some(a), Some(b)) = (a, b) else {
        return None;
    };
    Some(a + b)
}
"##,
        [
            "assert_eq!(sum_pair(Some(0), Some(3)), Some(3));",
            "assert_eq!(sum_pair(Some(8), None), None);",
            "assert_eq!(sum_pair(None, Some(8)), None);",
            "assert_eq!(sum_pair(None, None), None);",
            "assert_eq!(sum_pair(Some(7), Some(9)), Some(16));",
        ],
    ),
    practice!(
        "rb_c7e02_restaurant_challenge_catalog",
        "rb_c7e02_restaurant",
        "Group internal and public module code",
        "Group the pricing code in `mod catalog`. The caller needs its total without knowing the internal fee breakdown.",
        rules["Expose `pub fn total(n: u32) -> u32`. The fee is three per unit plus a flat charge of two; totals fit in `u32`."],
        example("catalog::total(5)", "17"),
        "To practice visibility, put the per-unit fee in a separate private helper. Its public caller can reach it without exposing it as part of the API.",
        r##"mod catalog {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"mod catalog {
    fn fee(n: u32) -> u32 {
        n * 3
    }

    pub fn total(n: u32) -> u32 {
        fee(n) + 2
    }
}
"##,
        [
            "assert_eq!(catalog::total(5), 17);",
            "assert_eq!(catalog::total(0), 2);",
            "assert_eq!(catalog::total(1), 5);",
            "assert_eq!(catalog::total(8), 26);",
        ],
    ),
    practice!(
        "rb_c7e03_challenge_sibling_path",
        "rb_c7e03",
        "Reach a helper through its parent module",
        "Create sibling modules storage and cart under shop.",
        rules["Expose `shop::cart::active(total: u32) -> u32`. Reserve one quarter of the total seats, rounded down, and return the rest.", "For this module exercise, put the reservation calculation in `storage::reserved` and expose only `cart` outside `shop`."],
        example("shop::cart::active(8)", "6"),
        "Try a relative path: `super` takes you from `cart` back to `shop`. From there, follow the path to the sibling module.",
        r##"mod shop {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"mod shop {
    mod storage {
        pub fn reserved(total: u32) -> u32 {
            total / 4
        }
    }

    pub mod cart {
        pub fn active(total: u32) -> u32 {
            total - super::storage::reserved(total)
        }
    }
}
"##,
        [
            "assert_eq!(shop::cart::active(8), 6);",
            "assert_eq!(shop::cart::active(0), 0);",
            "assert_eq!(shop::cart::active(3), 3);",
            "assert_eq!(shop::cart::active(11), 9);",
        ],
    ),
    practice!(
        "rb_c7e04_challenge_import_alias",
        "rb_c7e04",
        "Rename an imported helper",
        "The checker provides catalog::lookup(u8) -> u16, which maps a code to a rate.",
        rules["Make the provided lookup callable as `rate(code)` at module scope. In `bill`, multiply `units` by the lookup result.", "Test products fit in u16."],
        example("bill(1, 5)", "20"),
        "The lookup is supplied by the checker; do not reimplement its rate table. A `use` statement with `as` gives that item a second name here.",
        r##"fn bill(code: u8, units: u16) -> u16 {
    todo!("Replace this with your code");
}
"##,
        r##"mod catalog {
    pub fn lookup(code: u8) -> u16 {
        3 + u16::from(code)
    }
}
"##,
        r##"use catalog::lookup as rate;

fn bill(code: u8, units: u16) -> u16 {
    units * rate(code)
}
"##,
        [
            "assert_eq!(bill(1, 5), 20);",
            "assert_eq!(bill(2, 0), 0);",
            "assert_eq!(bill(7, 4), 40);",
            "assert_eq!(rate(0), 3);",
        ],
    ),
    practice!(
        "rb_c8e01_challenge_make_schedule",
        "rb_c8e01",
        "Grow a short vector",
        "Construct a vector with two supplied readings in order.",
        rules["If repeat is true, append the first reading once more.", "Return the vector."],
        example("schedule(3, 7, false)", "vec![3, 7]"),
        "Build a mutable vector with the first two readings, then push the first again only when repeat is true.",
        r##"fn schedule(first: u32, second: u32, repeat: bool) -> Vec<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn schedule(first: u32, second: u32, repeat: bool) -> Vec<u32> {
    let mut v = vec![first, second];
    if repeat {
        v.push(first);
    }
    v
}
"##,
        [
            "assert_eq!(schedule(3, 7, false), vec![3, 7]);",
            "assert_eq!(schedule(3, 7, true), vec![3, 7, 3]);",
            "assert_eq!(schedule(0, 0, true), vec![0, 0, 0]);",
            "assert_eq!(schedule(9, 9, false), vec![9, 9]);",
        ],
    ),
    practice!(
        "rb_c8e01_get_challenge_safe_seat",
        "rb_c8e01_get",
        "Read by position without a panic",
        "Given a borrowed vector and a 1-based position, return the reading as Some or return None for zero and out-of-range positions.",
        example("seat_at(&vec![12, 34], 1)", "Some(12)"),
        "Handle zero before subtracting one so indexing doesn't underflow, then look up the zero-based index safely.",
        r##"fn seat_at(seats: &Vec<u16>, position: usize) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn seat_at(seats: &Vec<u16>, position: usize) -> Option<u16> {
    if position == 0 {
        None
    } else {
        seats.get(position - 1).copied()
    }
}
"##,
        [
            "assert_eq!(seat_at(&vec![12, 34], 1), Some(12));",
            "assert_eq!(seat_at(&vec![12, 34], 2), Some(34));",
            "assert_eq!(seat_at(&vec![7], 0), None);",
            "assert_eq!(seat_at(&vec![], 1), None);",
            "assert_eq!(seat_at(&vec![7], 2), None);",
        ],
    ),
    practice!(
        "rb_c8e01_iterate_challenge_floor",
        "rb_c8e01_iterate",
        "Raise low readings in place",
        "In the original vector, raise every reading below `minimum` to that value.",
        rules["Readings at or above minimum stay unchanged; return nothing."],
        example(
            "Floor 4 applied to [-1, 4, 8]",
            "[4, 4, 8] in the original vector"
        ),
        "Try a loop over mutable references. Decide what value to compare, then write back through the reference only when it is below the floor.",
        r##"fn raise_floor(readings: &mut Vec<i32>, minimum: i32) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn raise_floor(readings: &mut Vec<i32>, minimum: i32) {
    for value in readings {
        if *value < minimum {
            *value = minimum;
        }
    }
}
"##,
        [
            "let mut v = vec![-1, 4, 8]; raise_floor(&mut v, 4); assert_eq!(v, vec![4, 4, 8]);",
            "let mut v = vec![]; raise_floor(&mut v, 1); assert!(v.is_empty());",
            "let mut v = vec![5, 1]; raise_floor(&mut v, 0); assert_eq!(v, vec![5, 1]);",
            "let mut v = vec![-10, -2]; raise_floor(&mut v, -5); assert_eq!(v, vec![-5, -2]);",
        ],
    ),
    practice!(
        "rb_c8e01_cells_challenge_aggregate_cells",
        "rb_c8e01_cells",
        "Read only the numeric cells",
        "Define enum Cell with Items(u16) and Label(String) variants.",
        rules["Return the sum of `Items` counts as `u32`; ignore every `Label` and leave the vector intact. You can assume the sum fits."],
        example("Items(3), Label(\"box\"), Items(7)", "10"),
        "Match each borrowed cell. A label containing textual digits is still a label, not an item count.",
        r##"// Define the Cell enum above this function.
fn item_total(cells: &Vec<Cell>) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"enum Cell {
    Items(u16),
    Label(String),
}

fn item_total(cells: &Vec<Cell>) -> u32 {
    let mut total = 0;
    for cell in cells {
        match cell {
            Cell::Items(count) => total += u32::from(*count),
            Cell::Label(_) => {}
        }
    }
    total
}
"##,
        [
            r##"let v = vec![Cell::Items(3), Cell::Label(String::from("box")), Cell::Items(7)]; assert_eq!(item_total(&v), 10); assert_eq!(v.len(), 3);"##,
            r##"assert_eq!(item_total(&vec![Cell::Label(String::from("5"))]), 0);"##,
            "assert_eq!(item_total(&vec![Cell::Items(40000), Cell::Items(40000)]), 80000);",
            "assert_eq!(item_total(&vec![]), 0);",
        ],
    ),
    practice!(
        "rb_c8e01_drop_challenge_inner_vec",
        "rb_c8e01_drop",
        "Carry a result out of a shorter scope",
        "Return the total of three readings: `a`, `b`, and `b` again. The intermediate collection is not part of the returned value.",
        rules["For scope practice, put the three readings in a vector inside an inner expression block and carry just its sum out.", "Each intermediate sum fits in `i32`."],
        example("temporary_total(1, 7)", "15"),
        "A block can return its final expression without a semicolon. That value can outlive local variables declared inside the block.",
        r##"fn temporary_total(a: i32, b: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn temporary_total(a: i32, b: i32) -> i32 {
    {
        let mut v = Vec::new();
        v.push(a);
        v.push(b);
        v.push(b);
        v[0] + v[1] + v[2]
    }
}
"##,
        [
            "assert_eq!(temporary_total(1, 7), 15);",
            "assert_eq!(temporary_total(9, -3), 3);",
            "assert_eq!(temporary_total(0, 0), 0);",
            "assert_eq!(temporary_total(-4, -5), -14);",
        ],
    ),
    practice!(
        "rb_c8e02_challenge_join_label",
        "rb_c8e02",
        "Grow an owned label",
        "Build a String from prefix, append a single colon and then name with no extra spaces, and return the owned result.",
        example("tag(\"zone\", \"A\")", "\"zone:A\""),
        "Create a mutable String from prefix, then append a single char and a string slice.",
        r##"fn tag(prefix: &str, name: &str) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn tag(prefix: &str, name: &str) -> String {
    let mut s = String::from(prefix);
    s.push(':');
    s.push_str(name);
    s
}
"##,
        [
            r##"assert_eq!(tag("zone", "A"), "zone:A");"##,
            r##"assert_eq!(tag("", ""), ":");"##,
            r##"assert_eq!(tag("Café", "Étage"), "Café:Étage");"##,
            r##"assert_eq!(tag("bay", ""), "bay:");"##,
        ],
    ),
    practice!(
        "rb_c8e02_join_challenge_join_owned",
        "rb_c8e02_join",
        "Build a label without consuming inputs",
        "Take two owned strings and return a 3-tuple containing their slash-separated combined label followed by both original strings.",
        example(
            "join_and_keep(String::from(\"C\"), String::from(\"5\"))",
            "(String::from(\"C/5\"), String::from(\"C\"), String::from(\"5\"))"
        ),
        "The label needs both strings, but the returned tuple also needs each original. Which formatting operation can use their contents without consuming either? Try `format!`.",
        r##"fn join_and_keep(left: String, right: String) -> (String, String, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn join_and_keep(left: String, right: String) -> (String, String, String) {
    (format!("{left}/{right}"), left, right)
}
"##,
        [
            r##"assert_eq!(join_and_keep(String::from("C"), String::from("5")), (String::from("C/5"), String::from("C"), String::from("5")));"##,
            r##"assert_eq!(join_and_keep(String::new(), String::from("A")), (String::from("/A"), String::new(), String::from("A")));"##,
            r##"assert_eq!(join_and_keep(String::from("é"), String::new()), (String::from("é/"), String::from("é"), String::new()));"##,
            r##"assert_eq!(join_and_keep(String::from("tic"), String::from("tac")), (String::from("tic/tac"), String::from("tic"), String::from("tac")));"##,
        ],
    ),
    practice!(
        "rb_c8e02_utf8_challenge_utf8_measure",
        "rb_c8e02_utf8",
        "Distinguish bytes from scalar values",
        "Return (byte_count, scalar_count) for any input slice.",
        rules["Count Unicode scalar values, not user-perceived grapheme clusters."],
        example("lengths(\"Café\")", "(5, 4)"),
        "In UTF-8, `é` here takes two bytes but is one scalar value. Compare what `.len()` counts with what `.chars()` yields.",
        r##"fn lengths(text: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn lengths(text: &str) -> (usize, usize) {
    (text.len(), text.chars().count())
}
"##,
        [
            r##"assert_eq!(lengths("Café"), (5, 4));"##,
            r##"assert_eq!(lengths("é🦀"), (6, 2));"##,
            r##"assert_eq!(lengths("e\u{301}"), (3, 2));"##,
            r##"assert_eq!(lengths(""), (0, 0));"##,
        ],
    ),
    practice!(
        "rb_c8e03_challenge_rate_lookup",
        "rb_c8e03",
        "Look up a rate without building a key",
        "Given a borrowed map of named rates and a borrowed name slice, return the matching rate as Some or None if missing.",
        example("Look up \"blue\" in {\"blue\": 7}", "Some(7)"),
        "HashMap::get accepts a &str for String keys and returns an Option of a reference.",
        r##"fn lookup(rates: &std::collections::HashMap<String, u32>, name: &str) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn lookup(rates: &std::collections::HashMap<String, u32>, name: &str) -> Option<u32> {
    rates.get(name).copied()
}
"##,
        [
            r##"let rates = std::collections::HashMap::from([(String::from("blue"), 7)]); assert_eq!(lookup(&rates, "blue"), Some(7));"##,
            r##"let rates = std::collections::HashMap::from([(String::from("blue"), 0)]); assert_eq!(lookup(&rates, "blue"), Some(0));"##,
            r##"let rates = std::collections::HashMap::from([(String::from("blue"), 7)]); assert_eq!(lookup(&rates, "green"), None);"##,
            r##"assert_eq!(lookup(&std::collections::HashMap::new(), "none"), None);"##,
        ],
    ),
    practice!(
        "rb_c8e03_ownership_challenge_map_move",
        "rb_c8e03_ownership",
        "Move two owned strings into a map",
        "Return a `HashMap` containing exactly the supplied key and its value.",
        example("pair(\"id\".into(), \"Z9\".into())", "{\"id\": \"Z9\"}"),
        "The caller already passed ownership of both strings. Try giving them directly to `insert`; there is no need to clone them.",
        r##"fn pair(key: String, value: String) -> std::collections::HashMap<String, String> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn pair(key: String, value: String) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    map.insert(key, value);
    map
}
"##,
        [
            r##"let m = pair(String::from("id"), String::from("Z9")); assert_eq!(m["id"], "Z9");"##,
            r##"assert_eq!(pair(String::new(), String::from("empty"))[""], "empty");"##,
            r##"let m = pair(String::from("A"), String::from("B")); assert_eq!(m.len(), 1); assert_eq!(m.get("A"), Some(&String::from("B")));"##,
        ],
    ),
    practice!(
        "rb_c8e03_entry_challenge_preserve_default",
        "rb_c8e03_entry",
        "Only initialize an absent count",
        "Insert default only when key is absent; leave any existing value (including zero) unchanged.",
        rules["Return the stored value."],
        example(
            "Empty map, key \"A\", default 5",
            "Return 5 and store \"A\" → 5."
        ),
        "Use entry with or_insert so an existing value—even zero—is never overwritten, then dereference the result.",
        r##"fn ensure_count(
    counts: &mut std::collections::HashMap<String, u32>,
    key: String,
    default: u32,
) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn ensure_count(
    counts: &mut std::collections::HashMap<String, u32>,
    key: String,
    default: u32,
) -> u32 {
    *counts.entry(key).or_insert(default)
}
"##,
        [
            r##"let mut m = std::collections::HashMap::new(); assert_eq!(ensure_count(&mut m, String::from("A"), 5), 5); assert_eq!(m["A"], 5);"##,
            r##"let mut m = std::collections::HashMap::from([(String::from("A"), 0)]); assert_eq!(ensure_count(&mut m, String::from("A"), 9), 0); assert_eq!(m["A"], 0);"##,
            r##"let mut m = std::collections::HashMap::from([(String::from("B"), 7)]); assert_eq!(ensure_count(&mut m, String::from("B"), 9), 7);"##,
            r##"let mut m = std::collections::HashMap::new(); assert_eq!(ensure_count(&mut m, String::from("C"), 3), 3); assert_eq!(ensure_count(&mut m, String::from("C"), 8), 3);"##,
        ],
    ),
    practice!(
        "rb_c8e03_count_challenge_count_initials",
        "rb_c8e03_count",
        "Group labels by their first character",
        "Return a map from the first Unicode scalar value of each non-empty label to the count of labels starting with it.",
        rules["Ignore empty labels. Uppercase and lowercase initials are separate keys, and each count fits in `u32`."],
        example(
            "initials(&[\"a\", \"ab\", \"B\", \"\"])",
            "{'a': 2, 'B': 1}"
        ),
        "Inspect the first char of each non-empty label, then use entry with a default of zero to count occurrences.",
        r##"fn initials(labels: &[&str]) -> std::collections::HashMap<char, u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn initials(labels: &[&str]) -> std::collections::HashMap<char, u32> {
    let mut map = std::collections::HashMap::new();
    for label in labels {
        if let Some(ch) = label.chars().next() {
            *map.entry(ch).or_insert(0) += 1;
        }
    }
    map
}
"##,
        [
            r##"assert_eq!(initials(&["a", "ab", "B", ""]), std::collections::HashMap::from([('a', 2), ('B', 1)]));"##,
            "assert!(initials(&[]).is_empty());",
            r##"assert_eq!(initials(&["á", "áb", "Á", "A", "a"]), std::collections::HashMap::from([('á', 2), ('Á', 1), ('A', 1), ('a', 1)]));"##,
            r##"assert!(initials(&["", ""]).is_empty());"##,
        ],
    ),
    practice!(
        "rb_c9e01_challenge_detect_invariant",
        "rb_c9e01",
        "Fail loudly on an impossible index",
        "Implement lane_index for a lane numbered 1 through 4.",
        rules["Return the zero-based index for valid input. Panic for any other input.", "Invalid input here is a programmer mistake."],
        example("lane_index(1)", "0"),
        "Check both ends of the valid range before subtracting one. Add a panic message that says which value the caller was expected to supply.",
        r##"fn lane_index(lane: u8) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn lane_index(lane: u8) -> usize {
    if !(1..=4).contains(&lane) {
        panic!("lane must be 1 through 4");
    }
    usize::from(lane - 1)
}"##,
        [
            "assert_eq!(lane_index(1), 0); assert_eq!(lane_index(4), 3);",
            "assert_eq!(lane_index(2), 1); assert_eq!(lane_index(3), 2);",
            "fn bad() { lane_index(0); } assert!(std::panic::catch_unwind(bad).is_err());",
            "fn bad() { lane_index(5); } assert!(std::panic::catch_unwind(bad).is_err());",
        ],
    ),
    practice!(
        "rb_c9e02_challenge_read_optional",
        "rb_c9e02",
        "Treat only a missing file as optional",
        "Read the named file as text and return its contents in Ok.",
        rules["If it is missing, return Ok with an empty String.", "Return every other I/O error rather than treating it as missing."],
        example("A readable file containing \"available\\n\"", "Ok(\"available\\n\".into())"),
        "Match the result from std::fs::read_to_string. Check error.kind() for ErrorKind::NotFound rather than catching every error.",
        r##"fn read_optional(path: &std::path::Path) -> std::io::Result<String> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn read_optional(path: &std::path::Path) -> std::io::Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => Ok(String::new()),
            _ => Err(error),
        },
    }
}"##,
        [
            r##"let p = std::path::Path::new("codestep_c9e02_present.txt");
        std::fs::write(p, "available\n").unwrap();
        let res = read_optional(p).unwrap();
        assert_eq!(res, "available\n");"##,
            r##"let p = std::path::Path::new("codestep_c9e02_missing.txt");
        assert_eq!(read_optional(p).unwrap(), "");"##,
            r##"let p = std::path::Path::new("codestep_c9e02_empty.txt");
        std::fs::write(p, "").unwrap();
        let res = read_optional(p).unwrap();
        assert_eq!(res, "");"##,
            r##"let p = std::path::Path::new("codestep_c9e02_invalid.txt");
        std::fs::write(p, [255]).unwrap();
        let err = read_optional(p).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);"##,
        ],
    ),
    practice!(
        "rb_c9e02_propagate_challenge_required_count",
        "rb_c9e02_propagate",
        "Propagate errors before counting text",
        "Read the required file as UTF-8 and return its byte length.",
        rules["Return the I/O error if reading fails; an empty file, by contrast, is a successful read."],
        example("File containing \"é!\"", "Ok(3)"),
        "Once read_to_string succeeds, len() gets its byte count. The ? operator exits before len on an Err.",
        r##"fn required_bytes(path: &std::path::Path) -> std::io::Result<usize> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn required_bytes(path: &std::path::Path) -> std::io::Result<usize> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.len())
}"##,
        [
            r##"let p = std::path::Path::new("codestep_c9e02_prop_utf8.txt");
        std::fs::write(p, "é!").unwrap();
        let res = required_bytes(p).unwrap();
        assert_eq!(res, 3);"##,
            r##"let p = std::path::Path::new("codestep_c9e02_prop_empty.txt");
        std::fs::write(p, "").unwrap();
        let res = required_bytes(p).unwrap();
        assert_eq!(res, 0);"##,
            r##"let p = std::path::Path::new("codestep_c9e02_prop_missing.txt");
        assert_eq!(
            required_bytes(p).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );"##,
            r##"let p = std::path::Path::new("codestep_c9e02_prop_invalid.txt");
        std::fs::write(p, [255]).unwrap();
        let err = required_bytes(p).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);"##,
        ],
    ),
    practice!(
        "rb_c9e02_option_challenge_weighted_first",
        "rb_c9e02_option",
        "Return early when a collection is empty",
        "Return the sum of the first and last readings, or None when there are no readings.",
        rules["For one reading, add that value twice. The sum fits in `u32`."],
        example("edge_sum(&[8, 1, 5])", "Some(13)"),
        "Both first and last return options. Use ? before operating on the borrowed contents.",
        r##"fn edge_sum(values: &[u32]) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn edge_sum(values: &[u32]) -> Option<u32> {
    let first = values.first()?;
    let last = values.last()?;
    Some(first + last)
}"##,
        [
            "assert_eq!(edge_sum(&[8, 1, 5]), Some(13));",
            "assert_eq!(edge_sum(&[]), None);",
            "assert_eq!(edge_sum(&[7]), Some(14));",
            "assert_eq!(edge_sum(&[0, 10, 4]), Some(4));",
        ],
    ),
    practice!(
        "rb_c9e02_boxed_challenge_read_quantity",
        "rb_c9e02_boxed",
        "Return two error types through one API",
        "Read a required file, trim its text, and parse it as u32.",
        rules["Preserve the actual error in the box: an I/O error when reading fails, or an integer parse error when the trimmed text is not a `u32`."],
        example("File containing \" 20\\n\"", "Ok(20)"),
        "Use `?` at each fallible step. `Box<dyn Error>` can carry the I/O error and the parse error without flattening them to text.",
        r##"fn quantity(path: &std::path::Path) -> Result<u32, Box<dyn std::error::Error>> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn quantity(path: &std::path::Path) -> Result<u32, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let value = text.trim().parse()?;
    Ok(value)
}"##,
        [
            r##"let p = std::path::Path::new("codestep_c9e02_box_valid.txt");
        std::fs::write(p, " 20\n").unwrap();
        let res = quantity(p).unwrap();
        assert_eq!(res, 20);"##,
            r##"let p = std::path::Path::new("codestep_c9e02_box_invalid.txt");
        std::fs::write(p, "hi").unwrap();
        let err = quantity(p).unwrap_err();
        assert!(err.is::<std::num::ParseIntError>());"##,
            r##"let p = std::path::Path::new("codestep_c9e02_box_blank.txt");
        std::fs::write(p, "   \n").unwrap();
        let err = quantity(p).unwrap_err();
        assert!(err.is::<std::num::ParseIntError>());"##,
            r##"let p = std::path::Path::new("codestep_c9e02_box_missing.txt");
        assert!(quantity(p).unwrap_err().is::<std::io::Error>());"##,
        ],
    ),
    practice!(
        "rb_c9e03_challenge_shipped_ports",
        "rb_c9e03",
        "Justify expect on constants you control",
        "Define const BASE_PORT: &str = \"8080\" and const DEV_PORT: &str = \"9000\".",
        rules["Implement `selected_port` to return the numeric value of the appropriate built-in port string.", "Choose `DEV_PORT` when `dev` is true and `BASE_PORT` otherwise."],
        example("selected_port(false)", "8080"),
        "Here `expect` has a justification: both built-in strings are valid `u16` values you control. Write a message explaining that invariant.",
        r##"fn selected_port(dev: bool) -> u16 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"const BASE_PORT: &str = "8080";
const DEV_PORT: &str = "9000";

fn selected_port(dev: bool) -> u16 {
    let port = if dev { DEV_PORT } else { BASE_PORT };
    port.parse().expect("built-in ports are valid u16 values")
}"##,
        [
            "assert_eq!(selected_port(false), 8080);",
            "assert_eq!(selected_port(true), 9000);",
            r##"assert_eq!((BASE_PORT, DEV_PORT), ("8080", "9000"));"##,
        ],
    ),
    practice!(
        "rb_c9e03_contract_challenge_private_rating",
        "rb_c9e03_contract",
        "Validate a rating at construction",
        "Under mod feedback, define pub struct Rating with one private u8 field.",
        rules["Implement pub fn new(value: u8) -> Option<Self> accepting values 1 through 5, and pub fn value(&self) -> u8 so callers can read the verified value."],
        example("feedback::Rating::new(1).unwrap().value()", "1"),
        "Keep the field private so callers outside feedback cannot construct a Rating without checking its range.",
        r##"mod feedback {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"mod feedback {
    pub struct Rating(u8);

    impl Rating {
        pub fn new(value: u8) -> Option<Self> {
            if (1..=5).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        pub fn value(&self) -> u8 {
            self.0
        }
    }
}"##,
        [
            "assert_eq!(feedback::Rating::new(1).unwrap().value(), 1);",
            "assert_eq!(feedback::Rating::new(3).unwrap().value(), 3);",
            "assert_eq!(feedback::Rating::new(5).unwrap().value(), 5);",
            "assert!(feedback::Rating::new(0).is_none()); assert!(feedback::Rating::new(6).is_none());",
        ],
    ),
    practice!(
        "rb_c10e01_challenge_minimum_nonempty",
        "rb_c10e01",
        "Find the minimum of an integer collection",
        "Return the smallest reading in `readings`, or `None` if the slice is empty.",
        rules["Leave the caller's input unchanged."],
        example("smallest(&[9, 2, 8])", "Some(2)"),
        "Try a single pass instead of sorting. What could you use as your initial minimum so both all-positive and all-negative slices work?",
        r##"fn smallest(readings: &[i32]) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn smallest(readings: &[i32]) -> Option<i32> {
    let mut best = *readings.first()?;
    for &value in readings {
        if value < best {
            best = value;
        }
    }
    Some(best)
}
"##,
        [
            "assert_eq!(smallest(&[9, 2, 8]), Some(2));",
            "assert_eq!(smallest(&[]), None);",
            "assert_eq!(smallest(&[-2, -9, -3]), Some(-9));",
            "assert_eq!(smallest(&[11]), Some(11));",
        ],
    ),
    practice!(
        "rb_c10e02_challenge_generic_first_min",
        "rb_c10e02",
        "Find a minimum without copying elements",
        "Implement a generic `minimum` function for `Ord` values.",
        rules["Borrow and return the smallest element, or `None` if the slice is empty.", "On ties, return the first matching element."],
        example("minimum(&[\"b\".to_owned(), \"a\".to_owned()])", "A reference to the String containing \"a\""),
        "Keep a reference to the best element so far and replace it only on a strict `<` comparison so ties preserve the earlier element.",
        r##"fn minimum<T: Ord>(values: &[T]) -> Option<&T> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn minimum<T: Ord>(values: &[T]) -> Option<&T> {
    let mut best = values.first()?;
    for elem in values {
        if elem < best {
            best = elem;
        }
    }
    Some(best)
}
"##,
        [
            r##"let words = ["b".to_owned(), "a".to_owned()];
    assert_eq!(minimum(&words).unwrap(), "a");"##,
            "let nums = [2, -3, -3];\nassert!(std::ptr::eq(minimum(&nums).unwrap(), &nums[1]));",
            "assert_eq!(minimum(&[42]), Some(&42));",
            "assert_eq!(minimum::<u8>(&[]), None);",
        ],
    ),
    practice!(
        "rb_c10e02_point_challenge_generic_bounds",
        "rb_c10e02_point",
        "Store two endpoints of the same type",
        "Define a generic `RangePair<T>` struct with `start: T` and `end: T` fields.",
        rules["Implement `reverse` to return a `RangePair<T>` with `start` and `end` swapped. It must work even when `T` implements neither `Clone` nor `Copy`."],
        example(
            "RangePair { start: 3, end: 7 }",
            "RangePair { start: 7, end: 3 }"
        ),
        "Move the two `T` fields out of `pair` into the swapped `RangePair` literal; no `Clone` or `Copy` bound is necessary.",
        r##"// Define RangePair<T> above this function.
fn reverse<T>(pair: RangePair<T>) -> RangePair<T> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct RangePair<T> {
    start: T,
    end: T,
}

fn reverse<T>(pair: RangePair<T>) -> RangePair<T> {
    RangePair {
        start: pair.end,
        end: pair.start,
    }
}
"##,
        [
            "let swapped = reverse(RangePair { start: 3, end: 7 });\nassert_eq!((swapped.start, swapped.end), (7, 3));",
            r##"struct Point(String);
let swapped = reverse(RangePair {
    start: Point("West".to_owned()),
    end: Point("East".to_owned()),
});
assert_eq!((swapped.start.0.as_str(), swapped.end.0.as_str()), ("East", "West"));"##,
            "let swapped = reverse(RangePair { start: false, end: true });\nassert!(swapped.start && !swapped.end);",
        ],
    ),
    practice!(
        "rb_c10e02_mixup_challenge_generic_left_right",
        "rb_c10e02_mixup",
        "Pick fields from differently typed records",
        "Define `Pair<L, R>` with `left: L` and `right: R` fields.",
        rules["Implement `blend` to return a `Pair` keeping `left` from `first` and `right` from `second`, even when all four input field types differ."],
        example(
            "Pairs (\"A\", 0) and (false, 2.5)",
            "Pair { left: \"A\", right: 2.5 }"
        ),
        "The output type parameters are `L` and `Y`. Move those two fields directly into the returned `Pair` without cloning.",
        r##"// Define Pair<L, R> above this function.
fn blend<L, R, X, Y>(first: Pair<L, R>, second: Pair<X, Y>) -> Pair<L, Y> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct Pair<L, R> {
    left: L,
    right: R,
}

fn blend<L, R, X, Y>(first: Pair<L, R>, second: Pair<X, Y>) -> Pair<L, Y> {
    Pair {
        left: first.left,
        right: second.right,
    }
}
"##,
        [
            r##"let mixed = blend(
    Pair { left: "A", right: 0 },
    Pair { left: false, right: 2.5 },
);
assert_eq!((mixed.left, mixed.right), ("A", 2.5));"##,
            r##"let mixed = blend(
    Pair { left: String::from("L"), right: () },
    Pair { left: [0, 1], right: 8_u16 },
);
assert_eq!((mixed.left, mixed.right), ("L".to_owned(), 8));"##,
            "let mixed = blend(Pair { left: (), right: 8 }, Pair { left: 8, right: () });\nlet _: Pair<(), ()> = mixed;",
        ],
    ),
    practice!(
        "rb_c10e02_compile_challenge_generic_ticket_state",
        "rb_c10e02_compile",
        "Reuse one enum for differently typed states",
        "Define `Probe<T>` with variants `Value(T)` and `Missing`.",
        rules["Implement `from_option<T>` to turn `Some` into `Probe::Value` and `None` into `Probe::Missing` even when `T` cannot be cloned."],
        example("from_option(Some(3_u64))", "Probe::Value(3)"),
        "Match on `item` and move the inner value straight into `Probe::Value`.",
        r##"// Define Probe<T> above this function.
fn from_option<T>(item: Option<T>) -> Probe<T> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"enum Probe<T> {
    Value(T),
    Missing,
}

fn from_option<T>(item: Option<T>) -> Probe<T> {
    match item {
        Some(value) => Probe::Value(value),
        None => Probe::Missing,
    }
}
"##,
        [
            "assert!(matches!(from_option(Some(3_u64)), Probe::Value(3)));",
            r##"struct Message(String);
let Probe::Value(Message(text)) = from_option(Some(Message("hi".to_owned()))) else {
    panic!("expected Probe::Value");
};
assert_eq!(text, "hi");"##,
            "assert!(matches!(from_option::<bool>(None), Probe::Missing));",
        ],
    ),
    practice!(
        "rb_c10e03_challenge_label_traits",
        "rb_c10e03",
        "Give two record types a shared label API",
        "Define trait `Label` with `fn label(&self) -> String`.",
        rules["Define `Flight { code: String }` and `Belt { number: u8 }`, and implement `Label` for both to return `\"Flight <code>\"` and `\"Belt <number>\"`."],
        example("Flight { code: \"CZ8\".into() }.label()", "\"Flight CZ8\""),
        "Write one `impl Label for ...` block per struct and format each struct's field using `format!`.",
        r##"trait Label {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"trait Label {
    fn label(&self) -> String;
}

struct Flight {
    code: String,
}

struct Belt {
    number: u8,
}

impl Label for Flight {
    fn label(&self) -> String {
        format!("Flight {}", self.code)
    }
}

impl Label for Belt {
    fn label(&self) -> String {
        format!("Belt {}", self.number)
    }
}
"##,
        [
            r##"fn rendered<T: Label>(item: &T) -> String { item.label() }
assert_eq!(rendered(&Flight { code: "CZ8".into() }), "Flight CZ8");"##,
            r##"fn rendered<T: Label>(item: &T) -> String { item.label() }
assert_eq!(rendered(&Belt { number: 15 }), "Belt 15");
assert_eq!(rendered(&Flight { code: "QR5".into() }), "Flight QR5");"##,
            r##"assert_eq!(Belt { number: 0 }.label(), "Belt 0");"##,
        ],
    ),
    practice!(
        "rb_c10e03_bounds_challenge_prefixed_display",
        "rb_c10e03_bounds",
        "Accept any type satisfying one trait bound",
        "Implement `notice` for a borrowed value of any type implementing `std::fmt::Display`.",
        rules["Return `\"Ready: \"` followed by the value's display representation."],
        example("notice(&42)", "\"Ready: 42\""),
        "Keep the `std::fmt::Display` bound on `T` and format `item` directly rather than restricting to specific concrete types.",
        r##"fn notice<T: std::fmt::Display>(item: &T) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn notice<T: std::fmt::Display>(item: &T) -> String {
    format!("Ready: {item}")
}
"##,
        [
            r##"assert_eq!(notice(&42), "Ready: 42");"##,
            r##"assert_eq!(notice(&"now"), "Ready: now");"##,
            r##"struct Mark;
impl std::fmt::Display for Mark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OK")
    }
}
assert_eq!(notice(&Mark), "Ready: OK");"##,
        ],
    ),
    practice!(
        "rb_c10e03_return_challenge_display_notice",
        "rb_c10e03_return",
        "Return a value through a trait",
        "Implement `status` to return `impl std::fmt::Display`: display `\"online\"` when `is_online` is `true`, and `\"offline\"` when `false`.",
        rules["Use the same concrete return type in both branches while keeping it hidden from callers."],
        example("status(true).to_string()", "\"online\""),
        "Return-position `impl Display` permits only one underlying concrete type across all branches, such as `&str`.",
        r##"fn status(is_online: bool) -> impl std::fmt::Display {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn status(is_online: bool) -> impl std::fmt::Display {
    if is_online { "online" } else { "offline" }
}
"##,
        [
            r##"assert_eq!(status(true).to_string(), "online");"##,
            r##"assert_eq!(status(false).to_string(), "offline");"##,
            r##"let formatted = format!("[{} / {}]", status(true), status(false));
assert_eq!(formatted, "[online / offline]");"##,
        ],
    ),
    practice!(
        "rb_c10e03_conditional_challenge_render_only_display",
        "rb_c10e03_conditional",
        "Expose a method only for displayable pairs",
        "Define `Pair<T>` with fields `a: T` and `b: T` where any `T` may be stored.",
        rules["Implement `joined(&self) -> String` only when `T: std::fmt::Display`, returning `\"<a>/<b>\"`."],
        example("Pair { a: 3, b: 7 }.joined()", "\"3/7\""),
        "Keep `struct Pair<T>` unbounded and place the `Display` bound only on `impl<T: std::fmt::Display> Pair<T>`.",
        r##"impl<T: std::fmt::Display> Pair<T> {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"struct Pair<T> {
    a: T,
    b: T,
}

impl<T: std::fmt::Display> Pair<T> {
    fn joined(&self) -> String {
        format!("{}/{}", self.a, self.b)
    }
}
"##,
        [
            r##"assert_eq!(Pair { a: 3, b: 7 }.joined(), "3/7");"##,
            r##"assert_eq!(Pair { a: "north", b: "south" }.joined(), "north/south");"##,
            r##"let _non_display = Pair { a: vec![1], b: vec![2] };
assert_eq!(Pair { a: false, b: true }.joined(), "false/true");"##,
        ],
    ),
    practice!(
        "rb_c10e04_challenge_shorter_borrow",
        "rb_c10e04",
        "Return one of two borrowed labels",
        "Implement `shorter` to return the slice with fewer bytes, preferring `first` on a tie.",
        rules["Return a slice of one of the supplied inputs, not an owned string or a literal."],
        example("shorter(\"left\", \"longer\")", "\"left\""),
        "The result may refer to either argument, so give both borrows and the return type one shared lifetime. Use byte lengths and keep the first candidate on a tie.",
        r##"fn shorter<'a>(first: &'a str, second: &'a str) -> &'a str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn shorter<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() <= second.len() {
        first
    } else {
        second
    }
}
"##,
        [
            r##"let a = String::from("left");
assert_eq!(shorter(&a, "longer"), "left");"##,
            r##"let b = String::from("é");
assert_eq!(shorter("long", &b), "é");
assert_eq!(shorter("éé", "abc"), "abc");"##,
            r##"let first = String::from("AA");
let second = String::from("BB");
assert!(std::ptr::eq(shorter(&first, &second), first.as_str()));"##,
            r##"let long = String::from("longer");
{
    let short = String::from("ok");
    assert_eq!(shorter(&long, &short), "ok");
}"##,
        ],
    ),
    practice!(
        "rb_c10e04_excerpt_challenge_stored_borrow",
        "rb_c10e04_excerpt",
        "Store a borrowed label without allocating",
        "Define `LabelRef<'a>` with a field `text: &'a str`.",
        rules["Implement `wrap` to return a `LabelRef<'a>` borrowing `text` directly without allocating or transferring ownership."],
        example("wrap(\"desk\")", "LabelRef borrowing \"desk\""),
        "Declare `<'a>` on `struct LabelRef<'a>` and reuse `'a` in `wrap`'s parameter and return type.",
        r##"// Define LabelRef<'a> above this function.
fn wrap<'a>(text: &'a str) -> LabelRef<'a> {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"struct LabelRef<'a> {
    text: &'a str,
}

fn wrap<'a>(text: &'a str) -> LabelRef<'a> {
    LabelRef { text }
}
"##,
        [
            r##"let owned = String::from("desk");
let wrapped = wrap(&owned);
assert!(std::ptr::eq(wrapped.text, owned.as_str()));"##,
            r##"assert_eq!(wrap("é").text, "é");"##,
            r##"let owned = String::from("v1");
assert_eq!(wrap(&owned[1..]).text, "1");"##,
        ],
    ),
    practice!(
        "rb_c10e04_elision_challenge_elide_header",
        "rb_c10e04_elision",
        "Return a header with inferred lifetime",
        "Return the slice before the first newline, or the whole input if it contains none.",
        rules["The result must borrow the input. You may keep its lifetime elided, as in the starter."],
        example("header(\"first\\nsecond\")", "\"first\""),
        "A single `&str` parameter lets elision connect input and output lifetimes. Search for `'\\n'` to find the byte index to slice at.",
        r##"fn header(text: &str) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn header(text: &str) -> &str {
    if let Some(idx) = text.find('\n') {
        &text[..idx]
    } else {
        text
    }
}
"##,
        [
            r##"let lines = String::from("first\nsecond");
assert_eq!(header(&lines), "first");"##,
            r##"assert_eq!(header("\nsecond"), "");"##,
            r##"assert_eq!(header("a\nb\nc"), "a");"##,
            r##"assert_eq!(header("é"), "é");"##,
        ],
    ),
    practice!(
        "rb_c10e04_methods_challenge_receiver_label",
        "rb_c10e04_methods",
        "Tie the output borrow to the receiver",
        "Define `Tag<'a>` with `text: &'a str` and a method `prefer_own(&self, fallback: &str) -> &str` that always returns `self.text`.",
        rules["Keep `fallback` in the signature without returning it so its borrow may end sooner."],
        example("Tag \"stable\" with fallback \"other\"", "\"stable\""),
        "With `&self`, lifetime elision rule three ties the returned reference to `&self` rather than `fallback`.",
        r##"impl<'a> Tag<'a> {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"struct Tag<'a> {
    text: &'a str,
}

impl<'a> Tag<'a> {
    fn prefer_own(&self, _fallback: &str) -> &str {
        self.text
    }
}
"##,
        [
            r##"let text = "stable".to_owned();
let tag = Tag { text: &text };
let result;
{
    let tmp = String::from("temporary");
    result = tag.prefer_own(&tmp);
}
assert_eq!(result, "stable");"##,
            r##"let tag = Tag { text: "" };
assert_eq!(tag.prefer_own("fallback"), "");"##,
            r##"let tag = Tag { text: "é" };
assert_eq!(tag.prefer_own("x"), "é");"##,
        ],
    ),
    practice!(
        "rb_c10e04_static_challenge_static_severity",
        "rb_c10e04_static",
        "Return labels that outlive a block",
        r##"Return `"urgent"` when `urgent` is `true` and `"routine"` otherwise, using the `'static` lifetime in the signature."##,
        example("severity(true)", "\"urgent\""),
        "String literals already live for `'static`; return them directly without allocating a `String`.",
        r##"fn severity(urgent: bool) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn severity(urgent: bool) -> &'static str {
    if urgent { "urgent" } else { "routine" }
}
"##,
        [
            r##"let s: &'static str = severity(true);
assert_eq!(s, "urgent");"##,
            r##"assert_eq!(severity(false), "routine");"##,
            r##"let flag = false;
let label = severity(flag);
assert_eq!(label.len(), 7);"##,
        ],
    ),
    practice!(
        "rb_c10e05_challenge_annotated_pick",
        "rb_c10e05",
        "Return a borrow and display a typed label",
        "Return a pair: the longer slice between `a` and `b` in bytes (preferring `a` on ties), and `\"Picked: <label>\"` for any `label: T` implementing `std::fmt::Display`.",
        rules["The returned `&str` must borrow `a` or `b`, not `label`."],
        example("pick(\"north\", \"go\", 8)", "(\"north\", \"Picked: 8\")"),
        "Keep `'a` on `a`, `b`, and the returned `&'a str`, and bound `T` with `std::fmt::Display`. Formatting `label` produces an owned `String`.",
        r##"fn pick<'a, T: std::fmt::Display>(
    a: &'a str,
    b: &'a str,
    label: T,
) -> (&'a str, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn pick<'a, T: std::fmt::Display>(
    a: &'a str,
    b: &'a str,
    label: T,
) -> (&'a str, String) {
    let chosen = if a.len() >= b.len() { a } else { b };
    (chosen, format!("Picked: {label}"))
}
"##,
        [
            r##"let s = String::from("north");
assert_eq!(pick(&s, "go", 8), ("north", "Picked: 8".to_owned()));"##,
            r##"let s = String::from("south");
assert_eq!(pick("go", &s, false), ("south", "Picked: false".to_owned()));"##,
            r##"assert_eq!(pick("AA", "BB", "tie"), ("AA", "Picked: tie".to_owned()));"##,
            r##"let a = String::from("alpha");
let (picked, summary) = pick(&a, "hi", String::from("owned-tag"));
assert!(std::ptr::eq(picked, a.as_str()));
assert_eq!(summary, "Picked: owned-tag");"##,
        ],
    ),
];
