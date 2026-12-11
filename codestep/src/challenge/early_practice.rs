//! Authored transfer exercises for the first four Rust Book chapters.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static EARLY_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_s2g01_challenge_read_label",
        "rb_s2g01",
        "Trim a scanned label",
        "Return the slice with leading and trailing whitespace removed while preserving spaces inside it.",
        rules["A whitespace-only line returns an empty string."],
        example("label(\" AA 51\\n\")", "\"AA 51\""),
        "String slices have a method that strips leading and trailing whitespace and returns a borrowed &str without allocating a new String.",
        r##"fn label(line: &str) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn label(line: &str) -> &str {
    line.trim()
}
"##,
        [
            r##"assert_eq!(label(" AA 51\n"), "AA 51");"##,
            r##"assert_eq!(label("\tGate  b  \r\n"), "Gate  b");"##,
            r##"assert_eq!(label("\t \n"), "");"##,
            r##"assert_eq!(label("ready"), "ready");"##,
            r##"assert_eq!(label(""), "");"##,
        ],
    ),
    practice!(
        "rb_s2g03_challenge_compare_capacity",
        "rb_s2g03",
        "Compare a seat request",
        "Compare the number of requested seats with the available capacity.",
        rules["Return `\"space\"` when the request is smaller.", "Return `\"full\"` for an exact match.", "Return `\"overflow\"` when the request exceeds capacity."],
        example("compare_capacity(3, 5)", "\"space\""),
        "Use the same three-way cmp and match pattern from the lesson, comparing requested against capacity.",
        r##"fn compare_capacity(requested: u32, capacity: u32) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn compare_capacity(requested: u32, capacity: u32) -> &'static str {
    match requested.cmp(&capacity) {
        std::cmp::Ordering::Less => "space",
        std::cmp::Ordering::Equal => "full",
        std::cmp::Ordering::Greater => "overflow",
    }
}
"##,
        [
            r##"assert_eq!(compare_capacity(3, 5), "space");"##,
            r##"assert_eq!(compare_capacity(0, 1), "space");"##,
            r##"assert_eq!(compare_capacity(20, 20), "full");"##,
            r##"assert_eq!(compare_capacity(0, 0), "full");"##,
            r##"assert_eq!(compare_capacity(21, 20), "overflow");"##,
            r##"assert_eq!(compare_capacity(1, 0), "overflow");"##,
        ],
    ),
    practice!(
        "rb_c3e01_challenge_track_stock",
        "rb_c3e01",
        "Update a stock count",
        "Start a mutable stock count at initial, add the arriving stock, then subtract what shipped.",
        rules["Return the result."],
        example("stock_after(12, 4, 9)", "7"),
        "Declare one mutable binding with let mut and reassign it twice rather than declaring a second binding.",
        r##"fn stock_after(initial: i32, arrived: i32, shipped: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn stock_after(initial: i32, arrived: i32, shipped: i32) -> i32 {
    let mut stock = initial;
    stock = stock + arrived;
    stock = stock - shipped;
    stock
}
"##,
        [
            "assert_eq!(stock_after(12, 4, 9), 7);",
            "assert_eq!(stock_after(6, 3, 0), 9);",
            "assert_eq!(stock_after(1, 1, 2), 0);",
            "assert_eq!(stock_after(0, 5, 2), 3);",
        ],
    ),
    practice!(
        "rb_c3e01_constants_challenge_seconds",
        "rb_c3e01_constants",
        "Set a fixed conversion",
        "Declare a top-level const SECONDS_PER_MINUTE: u32 and implement fn to_seconds(minutes: u32) -> u32.",
        rules["Multiply by the constant.", "The inputs and results fit in u32."],
        example("SECONDS_PER_MINUTE", "60_u32"),
        "A const declaration always requires an explicit type annotation. The checker both calls to_seconds and reads SECONDS_PER_MINUTE.",
        r##"fn to_seconds(minutes: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"const SECONDS_PER_MINUTE: u32 = 60;

fn to_seconds(minutes: u32) -> u32 {
    minutes * SECONDS_PER_MINUTE
}
"##,
        [
            r####"let unit: u32 = SECONDS_PER_MINUTE;
assert_eq!(unit, 60);
assert_eq!(to_seconds(2), 120);"####,
            "assert_eq!(to_seconds(0), 0);",
            r####"assert_eq!(to_seconds(1), 60);"####,
            "assert_eq!(to_seconds(13), 780);",
        ],
    ),
    practice!(
        "rb_c3e01_shadowing_challenge_parsing_zone",
        "rb_c3e01_shadowing",
        "Turn a label into a number",
        "Trim the text and parse it as a u32, shadowing label as its type changes from text to number.",
        rules["Every input is a valid number after trimming."],
        example("zone_number(\" 42 \")", "42"),
        "Use a fresh let binding with the same name instead of mut. Annotate the parsed binding's type if the compiler asks for it.",
        r##"fn zone_number(label: &str) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn zone_number(label: &str) -> u32 {
    let label: u32 = label.trim().parse().unwrap();
    label
}
"##,
        [
            r##"assert_eq!(zone_number(" 42 "), 42);"##,
            r##"assert_eq!(zone_number("\t0007\n"), 7);"##,
            r##"assert_eq!(zone_number("0"), 0);"##,
            r##"assert_eq!(zone_number("105"), 105);"##,
        ],
    ),
    practice!(
        "rb_c3e02_challenge_type_width",
        "rb_c3e02",
        "Widen a passenger count",
        "Add the counts without overflow. Either count may be as high as 255.",
        example("combined_count(250, 255)", "505"),
        "Widen both operands to u16 before adding them. Widening after an 8-bit addition overflows when the sum exceeds 255.",
        r##"fn combined_count(a: u8, b: u8) -> u16 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn combined_count(a: u8, b: u8) -> u16 { u16::from(a) + u16::from(b) }",
        [
            "assert_eq!(combined_count(2, 5), 7);",
            "assert_eq!(combined_count(255, 255), 510);",
            "assert_eq!(combined_count(200, 72), 272);",
            "assert_eq!(combined_count(0, 0), 0);",
        ],
    ),
    practice!(
        "rb_c3e02_floats_challenge_average",
        "rb_c3e02_floats",
        "Keep the fractional part",
        "Return the mean of two readings without rounding to an integer.",
        rules["Test values are small finite numbers."],
        example("average(4.0, 5.0)", "4.5"),
        "Divide the sum by a floating-point literal (with a decimal point) so the fractional part is preserved.",
        r##"fn average(a: f64, b: f64) -> f64 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn average(a: f64, b: f64) -> f64 { (a + b) / 2.0 }",
        [
            "assert_eq!(average(4.0, 5.0), 4.5);",
            "assert_eq!(average(-2.0, 1.0), -0.5);",
            "assert_eq!(average(0.25, 0.5), 0.375);",
            "assert_eq!(average(1.0, 2.0), 1.5);",
        ],
    ),
    practice!(
        "rb_c3e02_operations_challenge_leftover",
        "rb_c3e02_operations_remainder",
        "Find the unpacked items",
        "Pack `count` items into boxes that each hold `box_size` items. Return the number left over after filling as many boxes as possible.",
        rules["Each box holds at least one item.", "If every item fits into full boxes, return `0`."],
        example("leftover(25, 6)", "1"),
        "Try subtracting one full box at a time. Stop when the number left is smaller than a box. Which operation in the lesson gives the same result?",
        r##"fn leftover(count: u32, box_size: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn leftover(count: u32, box_size: u32) -> u32 { count % box_size }",
        [
            "assert_eq!(leftover(25, 6), 1);",
            "assert_eq!(leftover(12, 4), 0);",
            "assert_eq!(leftover(3, 8), 3);",
            "assert_eq!(leftover(0, 5), 0);",
        ],
    ),
    practice!(
        "rb_c3e02_booleans_chars_challenge_allowed",
        "rb_c3e02_booleans_chars",
        "Read a clearance signal",
        "Clearance is granted only if the seal is the character G and the verification flag is true.",
        example("allowed('G', true)", "true"),
        "A char literal uses single quotes. Combine both checks with the logical AND operator.",
        r##"fn allowed(seal: char, verified: bool) -> bool {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn allowed(seal: char, verified: bool) -> bool { seal == 'G' && verified }",
        [
            "assert!(allowed('G', true));",
            "assert!(!allowed('G', false));",
            "assert!(!allowed('g', true));",
            "assert!(!allowed('🔒', false));",
            "assert!(!allowed('🔒', true));",
        ],
    ),
    practice!(
        "rb_c3e02_tuples_challenge_dimensions",
        "rb_c3e02_tuples",
        "Swap a pair of dimensions",
        "The input is (width, height); the output must flip them. For example, (2, 4) becomes (4, 2).",
        example("rotate((2, 4))", "(4, 2)"),
        "Destructure the tuple into two named bindings or read its fields with .0 and .1.",
        r##"fn rotate(size: (u16, u16)) -> (u16, u16) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn rotate((width, height): (u16, u16)) -> (u16, u16) { (height, width) }",
        [
            "assert_eq!(rotate((2, 4)), (4, 2));",
            "assert_eq!(rotate((7, 0)), (0, 7));",
            "assert_eq!(rotate((3, 3)), (3, 3));",
            "assert_eq!(rotate((0, 9)), (9, 0));",
        ],
    ),
    practice!(
        "rb_c3e02_arrays_challenge_outer_pair",
        "rb_c3e02_arrays",
        "Read the outer readings",
        "Return a two-element tuple `(i32, i32)` containing the first reading, then the last. Do not sum or sort the array.",
        example("outer_pair([7, 12, 1, 9])", "(7, 9)"),
        "Array indices start at zero. Check what the final valid index is for a 4-element array.",
        r##"fn outer_pair(readings: [i32; 4]) -> (i32, i32) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn outer_pair(readings: [i32; 4]) -> (i32, i32) { (readings[0], readings[3]) }",
        [
            "assert_eq!(outer_pair([7, 12, 1, 9]), (7, 9));",
            "assert_eq!(outer_pair([-1, 3, 5, 0]), (-1, 0));",
            "assert_eq!(outer_pair([6, 6, 6, 6]), (6, 6));",
            "assert_eq!(outer_pair([10, 20, 30, 40]), (10, 40));",
        ],
    ),
    practice!(
        "rb_c3e03_challenge_flight_minutes",
        "rb_c3e03",
        "Convert a flight duration",
        "A flight duration arrives as hours, then minutes. Use the helper in the starter code to return the total number of minutes.",
        rules["The minutes part is between 0 and 59.", "Leave the helper unchanged."],
        example("flight_minutes(2, 15)", "135"),
        "Compare the parameter names in the two signatures. Both values are `u32`, so the compiler cannot tell whether the arguments are in the right order.",
        r##"fn minutes_from_parts(minutes: u32, hours: u32) -> u32 {
    hours * 60 + minutes
}

fn flight_minutes(hours: u32, minutes: u32) -> u32 {
    todo!("Call the helper and return its result");
}
"##,
        "",
        r##"fn minutes_from_parts(minutes: u32, hours: u32) -> u32 {
    hours * 60 + minutes
}

fn flight_minutes(hours: u32, minutes: u32) -> u32 {
    minutes_from_parts(minutes, hours)
}
"##,
        [
            "assert_eq!(flight_minutes(2, 15), 135);",
            "assert_eq!(flight_minutes(0, 45), 45);",
            "assert_eq!(flight_minutes(3, 0), 180);",
            "assert_eq!(flight_minutes(1, 59), 119);",
        ],
    ),
    practice!(
        "rb_c3e03_block_value_challenge_scoped_subtotal",
        "rb_c3e03_block_value",
        "Compute a block subtotal",
        "Inside a block, bind the subtotal to unit times count and use it as the block's value.",
        rules["Return that value.", "Test values fit in i32."],
        example("subtotal(3, 7)", "21"),
        "Leave off the semicolon on the final expression inside the block; adding one changes the block's value to ().",
        r##"fn subtotal(unit: i32, count: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn subtotal(unit: i32, count: i32) -> i32 {
    let result = {
        let price = unit * count;
        price
    };
    result
}
"##,
        [
            "assert_eq!(subtotal(3, 7), 21);",
            "assert_eq!(subtotal(8, 0), 0);",
            "assert_eq!(subtotal(4, 5), 20);",
            "assert_eq!(subtotal(0, 0), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_challenge_delivery_fee",
        "rb_c3e05",
        "Charge only below the threshold",
        "Charge 12 when the order is below the minimum and 0 otherwise.",
        example("delivery_fee(49, 50)", "12"),
        "Test the boundary case where order_value equals minimum: that order meets the threshold and pays 0.",
        r##"fn delivery_fee(order_value: u32, minimum: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn delivery_fee(order_value: u32, minimum: u32) -> u32 {
    if order_value < minimum { 12 } else { 0 }
}
"##,
        [
            "assert_eq!(delivery_fee(49, 50), 12);",
            "assert_eq!(delivery_fee(50, 50), 0);",
            "assert_eq!(delivery_fee(80, 50), 0);",
            "assert_eq!(delivery_fee(5, 10), 12);",
        ],
    ),
    practice!(
        "rb_c3e05_ladder_challenge_priority",
        "rb_c3e05_ladder",
        "Pick the first applicable status",
        "Return \"late\" for negative minutes, \"now\" from 0 through 10, and \"later\" otherwise.",
        example("priority(-7)", "\"late\""),
        "Negative values are also less than or equal to 10, so order the conditions from most specific to broader.",
        r##"fn priority(minutes: i32) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn priority(minutes: i32) -> &'static str {
    if minutes < 0 {
        "late"
    } else if minutes <= 10 {
        "now"
    } else {
        "later"
    }
}
"##,
        [
            r##"assert_eq!(priority(-7), "late");"##,
            r##"assert_eq!(priority(0), "now");"##,
            r##"assert_eq!(priority(10), "now");"##,
            r##"assert_eq!(priority(11), "later");"##,
        ],
    ),
    practice!(
        "rb_c3e05_if_value_challenge_show_units",
        "rb_c3e05_if_value",
        "Give both branches a value",
        "Bind the result of an if expression to a variable: use negative units for outgoing and positive units otherwise. units is always nonnegative.",
        example("signed_count(7, true)", "-7"),
        "Both arms of the if expression must produce the same type (i32) without trailing semicolons.",
        r##"fn signed_count(units: i32, outgoing: bool) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn signed_count(units: i32, outgoing: bool) -> i32 {
    let delta = if outgoing { -units } else { units };
    delta
}
"##,
        [
            "assert_eq!(signed_count(7, true), -7);",
            "assert_eq!(signed_count(4, false), 4);",
            "assert_eq!(signed_count(0, true), 0);",
            "assert_eq!(signed_count(0, false), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_loop_value_challenge_smallest_power",
        "rb_c3e05_loop_value",
        "Stop at the first big enough power",
        "Start at 1, then double until the value is at least target.",
        rules["Use break with the resulting value. target is at most 1,000,000."],
        example("first_power_at_least(17)", "32"),
        "Check the exit condition before doubling so a target of 0 or 1 returns 1 immediately.",
        r##"fn first_power_at_least(target: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn first_power_at_least(target: u32) -> u32 {
    let mut value = 1;
    loop {
        if value >= target {
            break value;
        }
        value *= 2;
    }
}
"##,
        [
            "assert_eq!(first_power_at_least(17), 32);",
            "assert_eq!(first_power_at_least(1), 1);",
            "assert_eq!(first_power_at_least(32), 32);",
            "assert_eq!(first_power_at_least(0), 1);",
        ],
    ),
    practice!(
        "rb_c3e05_while_challenge_batches",
        "rb_c3e05_while",
        "Count full batches",
        "Use a `while` loop to count how many full batches of `size` fit into `items`.",
        rules["The batch size is positive and both inputs are small."],
        example("full_batches(13, 3)", "4"),
        "Track remaining items and completed batches separately, and stop before subtracting size would underflow u32.",
        r##"fn full_batches(items: u32, size: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn full_batches(mut items: u32, size: u32) -> u32 {
    let mut batches = 0;
    while items >= size {
        items -= size;
        batches += 1;
    }
    batches
}
"##,
        [
            "assert_eq!(full_batches(13, 3), 4);",
            "assert_eq!(full_batches(12, 4), 3);",
            "assert_eq!(full_batches(2, 4), 0);",
            "assert_eq!(full_batches(0, 5), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_array_challenge_count_cold",
        "rb_c3e05_array",
        "Count readings below zero",
        "Visit each reading in a for loop and count the negative ones. Zero is not negative.",
        example("below_freezing([-1, 2, 3, 0, -2])", "2"),
        "Keep one mutable counter and increment it only when reading < 0.",
        r##"fn below_freezing(readings: [i32; 5]) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn below_freezing(readings: [i32; 5]) -> u32 {
    let mut count = 0;
    for reading in readings {
        if reading < 0 {
            count += 1;
        }
    }
    count
}
"##,
        [
            "assert_eq!(below_freezing([-1, 2, 3, 0, -2]), 2);",
            "assert_eq!(below_freezing([0; 5]), 0);",
            "assert_eq!(below_freezing([-8; 5]), 5);",
            "assert_eq!(below_freezing([1, 2, 3, 4, 5]), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_range_challenge_reverse_digits",
        "rb_c3e05_range",
        "Build a numeric countdown",
        "Use a reversed range to pack the digits from start down to 1 into a number.",
        rules["Inputs range from 0 to 9. Return `0` for zero."],
        example("countdown(4)", "4321"),
        "Use an inclusive range (1..=start) reversed with .rev(). Shift the accumulator left by multiplying by 10 before adding each digit.",
        r##"fn countdown(start: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn countdown(start: u32) -> u32 {
    let mut result = 0;
    for digit in (1..=start).rev() {
        result = 10 * result + digit;
    }
    result
}
"##,
        [
            "assert_eq!(countdown(4), 4321);",
            "assert_eq!(countdown(1), 1);",
            "assert_eq!(countdown(9), 987654321);",
            "assert_eq!(countdown(0), 0);",
        ],
    ),
    practice!(
        "rb_c4e01_challenge_move_into_block",
        "rb_c4e01",
        "Make an inner owner",
        "Move label into a new binding inside an inner block, and evaluate the block to that new owner's byte length.",
        rules["Do not clone."],
        example("use_in_block(String::from(\"gate\"))", "4"),
        "Assigning label into an inner binding moves ownership into the block; return the measured usize, not the String.",
        r##"fn use_in_block(label: String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn use_in_block(label: String) -> usize {
    let length = {
        let inner = label;
        inner.len()
    };
    length
}
"##,
        [
            r##"assert_eq!(use_in_block(String::from("gate")), 4);"##,
            "assert_eq!(use_in_block(String::new()), 0);",
            r##"assert_eq!(use_in_block(String::from("é")), 2);"##,
            r##"assert_eq!(use_in_block(String::from("gate 4")), 6);"##,
        ],
    ),
    practice!(
        "rb_c4e01_string_challenge_extend_label",
        "rb_c4e01_string",
        "Extend the owned text",
        "Append suffix directly onto the owned label and return it without adding extra spaces.",
        example("append_suffix(\"Gate\".into(), \" C5\")", "\"Gate C5\""),
        "Bind the parameter as mutable so you can append in place with push_str before returning the String.",
        r##"fn append_suffix(label: String, suffix: &str) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn append_suffix(mut label: String, suffix: &str) -> String {
    label.push_str(suffix);
    label
}
"##,
        [
            r##"assert_eq!(append_suffix("Gate".into(), " C5"), "Gate C5");"##,
            r##"assert_eq!(append_suffix("A".into(), ""), "A");"##,
            r##"assert_eq!(append_suffix("".into(), "é"), "é");"##,
            r##"assert_eq!(append_suffix("".into(), ""), "");"##,
        ],
    ),
    practice!(
        "rb_c4e01_clone_challenge_keep_both",
        "rb_c4e01_clone",
        "Keep the original and edit the copy",
        "Return the unmodified original label and an independent copy with suffix appended, in that order.",
        example("copy_with_suffix(\"A\".into(), \"!\")", "(\"A\", \"A!\")"),
        "Deep-copy the owned String into a mutable binding before appending so the original stays valid to return.",
        r##"fn copy_with_suffix(label: String, suffix: &str) -> (String, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn copy_with_suffix(label: String, suffix: &str) -> (String, String) {
    let mut copy = label.clone();
    copy.push_str(suffix);
    (label, copy)
}
"##,
        [
            r##"assert_eq!(
    copy_with_suffix("A".into(), "!"),
    (String::from("A"), String::from("A!"))
);"##,
            r##"assert_eq!(
    copy_with_suffix("Gate ".into(), "3"),
    (String::from("Gate "), String::from("Gate 3"))
);"##,
            r##"assert_eq!(
    copy_with_suffix("".into(), ""),
    (String::new(), String::new())
);"##,
            r##"assert_eq!(
    copy_with_suffix("é".into(), "!"),
    (String::from("é"), String::from("é!"))
);"##,
        ],
    ),
    practice!(
        "rb_c4e01_copy_challenge_edit_copy",
        "rb_c4e01_copy",
        "Change only the copied count",
        "Copy count into a mutable binding, add extra to that copy, and return (original, updated).",
        rules["All test sums fit in u16."],
        example("count_pair(5, 3)", "(5, 8)"),
        "Because u16 implements Copy, assigning it into a mutable binding duplicates the value and leaves count unchanged.",
        r##"fn count_pair(count: u16, extra: u16) -> (u16, u16) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn count_pair(count: u16, extra: u16) -> (u16, u16) {
    let mut next = count;
    next += extra;
    (count, next)
}
"##,
        [
            "assert_eq!(count_pair(5, 3), (5, 8));",
            "assert_eq!(count_pair(7, 0), (7, 7));",
            "assert_eq!(count_pair(0, 19), (0, 19));",
            "assert_eq!(count_pair(65530, 5), (65530, 65535));",
        ],
    ),
    practice!(
        "rb_c4e01_functions_challenge_move_to_worker",
        "rb_c4e01_functions",
        "Transfer ownership to a worker",
        "Pass ownership of `label` from `handoff` to `consume_label`. Return its byte length.",
        rules["Implement both functions in the starter.", "Move the string without cloning it."],
        example("handoff(\"desk\".into())", "4"),
        "Once handoff passes the String by value, only consume_label owns it and can read its length before it drops.",
        r##"fn handoff(label: String) -> usize {
    todo!("Replace this with your code");
}

fn consume_label(label: String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn handoff(label: String) -> usize {
    consume_label(label)
}

fn consume_label(label: String) -> usize {
    label.len()
}
"##,
        [
            r##"assert_eq!(handoff("desk".into()), 4);"##,
            r##"assert_eq!(handoff("".into()), 0);"##,
            r##"assert_eq!(consume_label("é".into()), 2);"##,
            r##"assert_eq!(handoff("slot 9".into()), 6);"##,
        ],
    ),
    practice!(
        "rb_c4e01_returns_challenge_round_trip",
        "rb_c4e01_returns",
        "Send text out and get it back",
        "Have `mark` delegate to `finalize`, which takes ownership of the label.",
        rules["Append one `!` and return the updated string to the caller."],
        example("mark(\"Gate\".into())", "\"Gate!\""),
        "Pass the String by value into finalize and return the resulting String back out; no clone is needed.",
        r##"fn mark(label: String) -> String {
    todo!("Replace this with your code");
}

fn finalize(label: String) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn mark(label: String) -> String {
    finalize(label)
}

fn finalize(mut label: String) -> String {
    label.push('!');
    label
}
"##,
        [
            r##"assert_eq!(mark("Gate".into()), "Gate!");"##,
            r##"assert_eq!(mark("".into()), "!");"##,
            r##"assert_eq!(finalize("Wow!".into()), "Wow!!");"##,
            r##"assert_eq!(mark("é".into()), "é!");"##,
        ],
    ),
    practice!(
        "rb_c4e01_tuple_challenge_return_two",
        "rb_c4e01_tuple",
        "Return a label and its measured size",
        "Return the original owned label and its byte length in a tuple without cloning.",
        example("stamp(\"seat\".into())", "(String::from(\"seat\"), 4)"),
        "Save the byte length first; once the String moves into the tuple, the binding can no longer be read.",
        r##"fn stamp(label: String) -> (String, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn stamp(label: String) -> (String, usize) {
    let bytes = label.len();
    (label, bytes)
}
"##,
        [
            r##"assert_eq!(stamp("seat".into()), (String::from("seat"), 4));"##,
            r##"assert_eq!(stamp("".into()), (String::new(), 0));"##,
            r##"assert_eq!(stamp("é".into()), (String::from("é"), 2));"##,
            r##"assert_eq!(stamp("a-1".into()), (String::from("a-1"), 3));"##,
        ],
    ),
    practice!(
        "rb_c4e02_challenge_shared_reads",
        "rb_c4e02",
        "Read without taking ownership",
        "Return the sum of their byte lengths so a caller can pass the same String twice and keep using it afterward.",
        example(
            "Same string \"desk\" passed twice",
            "8, with \"desk\" unchanged"
        ),
        "Shared references allow multiple simultaneous reads without cloning or moving; sum their byte lengths directly.",
        r##"fn both_lengths(a: &String, b: &String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn both_lengths(a: &String, b: &String) -> usize {
    a.len() + b.len()
}
"##,
        [
            r##"let a = String::from("desk");
assert_eq!(both_lengths(&a, &a), 8);
assert_eq!(a, "desk");"##,
            r##"assert_eq!(both_lengths(&String::from("é"), &String::new()), 2);"##,
            "assert_eq!(both_lengths(&String::new(), &String::new()), 0);",
            r##"assert_eq!(both_lengths(&String::from("hi"), &String::from("world")), 7);"##,
        ],
    ),
    practice!(
        "rb_c4e02_mut_challenge_mark_in_place",
        "rb_c4e02_mut",
        "Update the caller's label",
        "Append mark onto the caller's String through the mutable reference and return nothing.",
        example("Append '!' to \"A\" in place", "\"A!\""),
        "Append a single char through the mutable borrow; the caller keeps ownership and observes the update.",
        r##"fn mark_in_place(label: &mut String, mark: char) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn mark_in_place(label: &mut String, mark: char) {
    label.push(mark);
}
"##,
        [
            r##"let mut s = String::from("A");
let _: () = mark_in_place(&mut s, '!');
assert_eq!(s, "A!");"##,
            r##"let mut s = String::new();
mark_in_place(&mut s, 'é');
assert_eq!(s, "é");"##,
            r##"let mut s = String::from("go");
mark_in_place(&mut s, ' ');
assert_eq!(s, "go ");"##,
            r##"let mut s = String::from("ok");
mark_in_place(&mut s, '9');
assert_eq!(s, "ok9");"##,
        ],
    ),
    practice!(
        "rb_c4e02_last_use_challenge_observe_then_write",
        "rb_c4e02_last_use",
        "Measure, then change the same text",
        "Read the starting byte length through a shared borrow, then after its last use append suffix via the mutable reference and return (before, after).",
        example(
            "Start with \"A\" and append \"BC\"",
            "(1, 3), with the label now \"ABC\""
        ),
        "Store the initial byte length in a usize before mutating so the shared borrow ends before the write begins.",
        r##"fn note_growth(label: &mut String, suffix: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn note_growth(label: &mut String, suffix: &str) -> (usize, usize) {
    let shared = &*label;
    let before = shared.len();
    label.push_str(suffix);
    (before, label.len())
}
"##,
        [
            r##"let mut text = String::from("A");
assert_eq!(note_growth(&mut text, "BC"), (1, 3));
assert_eq!(text, "ABC");"##,
            r##"let mut text = String::new();
assert_eq!(note_growth(&mut text, "é"), (0, 2));
assert_eq!(text, "é");"##,
            r##"let mut text = String::from("ok");
assert_eq!(note_growth(&mut text, ""), (2, 2));"##,
            r##"let mut text = String::from("é");
assert_eq!(note_growth(&mut text, "!"), (2, 3));
assert_eq!(text, "é!");"##,
        ],
    ),
    practice!(
        "rb_c4e03_challenge_label_prefix",
        "rb_c4e03",
        "Borrow the part before a dash",
        "Return a string slice before the first ASCII '-' byte, or the entire label when no dash is present.",
        rules["Inputs may contain multibyte Unicode characters."],
        example("before_dash(&String::from(\"G7-Cairo\"))", "\"G7\""),
        "Scan as_bytes() with enumerate for b'-'. Because ASCII '-' is one byte, slicing &label[..i] lands on a valid UTF-8 boundary.",
        r##"fn before_dash(label: &String) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn before_dash(label: &String) -> &str {
    for (i, &b) in label.as_bytes().iter().enumerate() {
        if b == b'-' {
            return &label[..i];
        }
    }
    &label[..]
}
"##,
        [
            r##"assert_eq!(before_dash(&String::from("G7-Cairo")), "G7");"##,
            r##"assert_eq!(before_dash(&String::from("é-X-Y")), "é");"##,
            r##"assert_eq!(before_dash(&String::from("solo")), "solo");"##,
            r##"assert_eq!(before_dash(&String::from("-start")), "");"##,
            r##"assert_eq!(before_dash(&String::new()), "");"##,
        ],
    ),
    practice!(
        "rb_c4e03_parameters_challenge_slice_flexible",
        "rb_c4e03_parameters",
        "Accept borrowed text from two sources",
        "Accept string literals, borrowed Strings, and string slices via &str, returning the byte length.",
        example("label_length(\"Gate\")", "4"),
        "Taking &str lets callers pass literals, &String values, or sub-slices without allocating or converting.",
        r##"fn label_length(label: &str) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn label_length(label: &str) -> usize {
    label.len()
}
"##,
        [
            r##"assert_eq!(label_length("Gate"), 4);"##,
            r##"let s = String::from("Café");
assert_eq!(label_length(&s), 5);"##,
            r##"let s = String::from("ABC");
assert_eq!(label_length(&s[1..]), 2);"##,
            r##"assert_eq!(label_length(""), 0);"##,
        ],
    ),
    practice!(
        "rb_c4e03_array_challenge_middle_slice",
        "rb_c4e03_array",
        "Borrow just the inner readings",
        "Return a slice borrowing the three middle elements without copying.",
        example("middle(&[9, 2, 4, 7, 0])", "&[2, 4, 7]"),
        "Array slice ranges are half-open [start..end], so include index 1 and stop at excluded index 4.",
        r##"fn middle(readings: &[i32; 5]) -> &[i32] {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn middle(readings: &[i32; 5]) -> &[i32] {
    &readings[1..4]
}
"##,
        [
            "assert_eq!(middle(&[9, 2, 4, 7, 0]), &[2, 4, 7]);",
            "assert_eq!(middle(&[0, -1, -2, -3, 4]), &[-1, -2, -3]);",
            "let a = [3, 8, 1, 8, 3];\nassert_eq!(middle(&a).as_ptr(), a[1..].as_ptr());",
            "assert_eq!(middle(&[-5, 0, 0, 0, 5]), &[0, 0, 0]);",
        ],
    ),
];
