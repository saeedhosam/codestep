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
        "Reconcile a stock count",
        "A counter tracks how many items started in stock. A delivery arrived and a shipment went out. Return the count after both movements.",
        example("stock_after(12, 4, 9)", "7"),
        "One mutable binding can represent the count before the delivery, after the delivery, and after the shipment. An input parameter is not mutable unless you say so.",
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
        "Convert minutes for a schedule",
        "A scheduling tool stores durations in seconds, but callers have whole minutes. Return the equivalent duration in seconds.",
        rules["Expose a top-level constant named `SECONDS_PER_MINUTE` with type `u32`.", "The test values and results fit in `u32`."],
        example("to_seconds(2)", "120"),
        "Use the named conversion rate so the unit is clear wherever the conversion is applied. `const` declarations require an explicit type.",
        r##"const SECONDS_PER_MINUTE: u32 = 0; // Replace 0 with the conversion rate.

fn to_seconds(minutes: u32) -> u32 {
    todo!("Convert the duration")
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
        "Read a printed zone number",
        "A scanned zone label can have whitespace around its number. Return the zone number as a `u32`.",
        rules["Every label contains a valid number once surrounding whitespace is removed."],
        example("zone_number(\" 42 \")", "42"),
        "You can give the parsed value the same name as the text with a new `let` binding. Reassigning the text binding cannot change its type.",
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
        "Combine counts without losing passengers",
        "Two counters each report at most 255 passengers. Return the total across both counters, even when it is greater than 255.",
        example("combined_count(250, 255)", "505"),
        "The addition uses the operand type, not the return type. Ask which value could overflow first.",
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
        "Return the average of two sensor readings. Keep the fractional part rather than rounding to a whole number.",
        rules["Test values are small finite numbers."],
        example("average(4.0, 5.0)", "4.5"),
        "The answer can lie between two whole numbers. Keep the arithmetic in the same numeric type as the readings.",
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
        "Return `true` only when the seal is the character 'G' and the request is verified.",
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
        "A rectangle turns 90 degrees. Its dimensions arrive as `(width, height)`; return the new width followed by the new height.",
        example("rotate((2, 4))", "(4, 2)"),
        "Each tuple field can be read separately or named by destructuring.",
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
        "Price a line item",
        "An order includes several copies of the same item. Return the charge for that line on the invoice.",
        rules["`unit` is the price of one item. `count` is how many were ordered.", "All test values and results fit in `i32`."],
        example("subtotal(3, 7)", "21"),
        "The supplied block gives its final expression to `charge`. A semicolon after that expression would make the block produce `()` instead.",
        r##"fn subtotal(unit: i32, count: i32) -> i32 {
    let charge = {
        todo!("Calculate the line charge")
    };
    charge
}
"##,
        "",
        r##"fn subtotal(unit: i32, count: i32) -> i32 {
    let charge = {
        unit * count
    };
    charge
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
        "Return the delivery fee: 12 for orders strictly below the minimum; otherwise 0.",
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
        "Return a departure label based on minutes remaining. Negative means `late`. From 0 through 10, including both endpoints, return `now`. Above 10, return `later`.",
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
        "Record the direction of a stock movement",
        "A stock system stores movements as signed numbers. Return a negative amount for stock going out, and a positive amount for stock coming in.",
        rules["`units` is nonnegative.", "No units moved means `0` in either direction."],
        example("signed_count(7, true)", "-7"),
        "The branches supply one value to the same binding. Both branches must have the same type.",
        r##"fn signed_count(units: i32, outgoing: bool) -> i32 {
    let movement = if outgoing {
        todo!("Outgoing amount")
    } else {
        todo!("Incoming amount")
    };
    movement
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
        "Choose a buffer size",
        "A buffer temporarily holds data. In this exercise it comes in sizes that double each time (1, 2, 4, 8, 16, 32, …). Return the smallest size with room for `target` items. For 17 items, 16 slots fall short by one, so you need 32.",
        rules["The smallest allowed capacity is 1.", "The target is at most 1,000,000."],
        example("first_power_at_least(17)", "32"),
        "Check whether the current capacity is big enough before growing it. A `break` can give the enclosing loop its final value.",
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
        "Return how many full batches of `size` fit into `items`. Ignore any items left over.",
        rules["The batch size is positive and both inputs are small."],
        example("full_batches(13, 3)", "4"),
        "To practice `while`, track how many items remain and how many batches are already full. Decide when there are no longer enough items for another batch.",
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
        "Count how many sensor readings are below freezing (0 °C). Return the number of readings, not their values.",
        rules["A reading of exactly zero is not below freezing."],
        example("below_freezing([-1, 2, 3, 0, -2])", "2"),
        "A `for` loop lets you compare each reading with the threshold independently.",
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
        "Return one number made from the digits `start` down to 1, in descending order.",
        rules["`start` is a single digit. Return `0` when it is zero."],
        example("countdown(4)", "4321"),
        "Think about how adding a last digit changes the place value of the digits already in the number. A range can visit the digits in reverse order.",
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
        "Measure a short-lived label",
        "A temporary label is owned inside the supplied block. Return its length in bytes to the surrounding function.",
        rules["The original string is no longer needed after the measurement."],
        example("use_in_block(String::from(\"gate\"))", "4"),
        "The inner assignment moves the string. The block can hand the byte count out without keeping that string alive outside its scope.",
        next("Use temporary.len() as the final expression of the block."),
        r##"fn use_in_block(label: String) -> usize {
    let byte_count = {
        let temporary = label;
        todo!("Measure the temporary label")
    };
    byte_count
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
        next("Try mut label in the signature, then call label.push_str(suffix)."),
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
        next("Try let mut edited = label.clone(). Append to edited, then return both bindings."),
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
        "Keep the old and new totals",
        "A count is shown before and after new items arrive. Return a two-element tuple `(u16, u16)` with the original count first and the updated count second.",
        rules["Test sums fit in `u16`."],
        example("count_pair(5, 3)", "(5, 8)"),
        "A `u16` can be copied by assigning it to another binding. The original remains available after the copy is updated.",
        next("Keep count as the first field. Add extra to its copy for the second field."),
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
        "Pass the owned label from `handoff` to `consume_label`. The worker measures its byte length; the caller gets that number back.",
        rules["Implement both functions in the starter."],
        example("handoff(\"desk\".into())", "4"),
        "A parameter of type `String`, not `&String`, takes ownership. Once handed off, the caller only needs the worker’s result.",
        next(
            "Make consume_label(label) the final expression of handoff. Measure label inside the worker."
        ),
        r##"fn handoff(label: String) -> usize {
    todo!("Hand the label to the worker")
}

fn consume_label(label: String) -> usize {
    todo!("Measure the label")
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
        "Send a label through a formatter",
        "Send the label to `finalize` and return the formatted text from `mark`.",
        rules["`finalize` appends exactly one `!`, even if the label already ends with one."],
        example("mark(\"Gate\".into())", "\"Gate!\""),
        "The formatter can take the string by value and give it back. The caller does not need to copy the original.",
        next(
            "In finalize, make the parameter mutable and push a single exclamation mark. Return the binding."
        ),
        r##"fn mark(label: String) -> String {
    todo!("Use the formatter")
}

fn finalize(label: String) -> String {
    todo!("Format and return the label")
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
        next("Call label.len() in a separate let statement before constructing the tuple."),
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
        "Measure two labels without taking them",
        "Return the combined byte length of the two labels. A caller can pass two different strings, or borrow the same string twice and keep using it.",
        example(
            "Same string \"desk\" passed twice",
            "8, with \"desk\" unchanged"
        ),
        "Several shared references can read the same text without moving or changing it.",
        next("Call len() through each reference and add those two numbers."),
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
        "Update the caller’s label",
        "Add the supplied character `mark` to the end of the caller’s label. The caller observes that change in the same string.",
        rules["The function returns no value."],
        example("Append '!' to \"A\" in place", "\"A!\""),
        "The `&mut String` gives permission to change the caller’s string without taking ownership.",
        next(
            "String::push accepts one char. The mutable reference already points to the right String."
        ),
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
        "Report the size before and after an edit",
        "Append `suffix` to the caller’s label and report the byte lengths before and after the change, in that order.",
        rules["Update the caller’s string rather than returning a replacement."],
        example(
            "Start with \"A\" and append \"BC\"",
            "(1, 3), with the label now \"ABC\""
        ),
        "If you measure through a shared borrow, keep the number, not the borrow. This lets that borrow end before you write.",
        next(
            "Save label.len() in before, call label.push_str(suffix), then measure the updated label."
        ),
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
        "Return the part of a label before its first hyphen (`-`). If there is no hyphen, return the entire label.",
        rules["The result is a borrowed slice.", "Labels may contain multibyte Unicode characters."],
        example("before_dash(&String::from(\"G7-Cairo\"))", "\"G7\""),
        "For a UTF-8 slice, use a byte position on a character boundary. An ASCII hyphen is a valid place to stop.",
        next("Search with label.find('-'). If it returns None, use label.len() as the end index."),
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
        "Measure text no matter who owns it",
        "Return the byte length of borrowed text. The caller can supply a literal, borrow a `String`, or pass a slice of a longer label.",
        example("label_length(\"Gate\")", "4"),
        "A parameter of type `&str` supports each of those callers without allocating a second string.",
        next(
            "The len() method on a string slice counts bytes, including every byte of a multibyte character."
        ),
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
        "Return the three center readings from the five-element array as a single borrowed slice. Do not return either outside reading.",
        example("middle(&[9, 2, 4, 7, 0])", "&[2, 4, 7]"),
        "Slice ranges include the first index but not the ending index. Sketch the indices before choosing the two ends.",
        next("The center elements have indices 1, 2 and 3. The upper bound must be one past 3."),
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

// Optional encounter. Keep the numbered course and its completion denominator stable.
pub(super) static BOSS: ChallengeSpec = practice!(
    "rb_c4_boss_dispatch",
    "rb_c4e03_array",
    "The dispatch machine",
    "Repair a label printer. Implement `route` to borrow everything before the first colon, or the whole label if none exists. In `dispatch`, measure that route in bytes, append the supplied seal to the owned label, then return the updated label and the original route length.",
    rules["Keep spaces and punctuation exactly as supplied.", "Handle empty routes and UTF-8. Return a slice from the input in `route`."],
    example("dispatch(\"A:9\".into(), \"!\")", "(String::from(\"A:9!\"), 1)"),
    "Which information must survive the edit? A byte count can outlive a temporary borrow.",
    next("Find the first ':' byte or use the full length. Save route(&label).len() before calling push_str."),
    r#"fn route(label: &str) -> &str {
    todo!("Borrow the route")
}

fn dispatch(mut label: String, seal: &str) -> (String, usize) {
    todo!("Measure, seal and return")
}
"#,
    "",
    r#"fn route(label: &str) -> &str {
    &label[..label.find(':').unwrap_or(label.len())]
}

fn dispatch(mut label: String, seal: &str) -> (String, usize) {
    let length = route(&label).len();
    label.push_str(seal);
    (label, length)
}
"#,
    [
        r#"assert_eq!(route("A:9"), "A");
assert_eq!(dispatch("A:9".into(), "!"), ("A:9!".into(), 1));"#,
        r#"let input = String::from("é:9:2");
let part = route(&input);
assert_eq!(part, "é");
assert_eq!(part.as_ptr(), input.as_ptr());
assert_eq!(dispatch(input, " ✓"), ("é:9:2 ✓".into(), 2));"#,
        r#"assert_eq!(route(":a"), "");
assert_eq!(dispatch(":a".into(), ""), (":a".into(), 0));"#,
        r#"assert_eq!(route(" a "), " a ");
assert_eq!(dispatch(" a ".into(), "xyz"), (" a xyz".into(), 3));"#,
        r#"assert_eq!(route(""), "");
assert_eq!(dispatch(String::new(), "é"), ("é".into(), 0));"#,
    ],
);
