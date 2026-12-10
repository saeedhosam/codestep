//! Authored transfer exercises for the first four Rust Book chapters.

use super::{ChallengeKind, ChallengeSpec};

macro_rules! practice {
    ($id:literal, $after:literal, $title:literal, $prompt:literal, $hint:literal,
     $starter:literal, $support:literal, $solution:literal, [$($case:literal),+ $(,)?] $(,)?) => {
        ChallengeSpec {
            id: $id,
            after_lesson: $after,
            kind: ChallengeKind::Function {
                support: $support,
                cases: &[$($case),+],
            },
            title: $title,
            starter: $starter,
            prompt: $prompt,
            hints: &[$hint],
            #[cfg(test)]
            reference_solution: Some($solution),
        }
    };
}

pub(super) static EARLY_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_s2g01_challenge_read_label",
        "rb_s2g01",
        "Trim a scanned label",
        "Implement fn label(line: &str) -> &str. Return the label with whitespace removed from both ends, but preserve spaces inside it. A whitespace-only line returns an empty string.",
        "Think about the step that removes the newline after read_line. There is no need to allocate a new String.",
        r##"fn label(line: &str) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn label(line: &str) -> &str { line.trim() }",
        [
            r##"assert_eq!(label(" AA 51\n"), "AA 51");"##,
            r##"assert_eq!(label("\tGate  b  \r\n"), "Gate  b");"##,
            r##"assert_eq!(label("\t \n"), "");"##,
        ],
    ),
    practice!(
        "rb_s2g03_challenge_compare_capacity",
        "rb_s2g03",
        "Compare a seat request",
        r##"Implement fn compare_capacity(requested: u32, capacity: u32) -> &'static str. Return "space" if seats remain, "full" if the amounts match, and "overflow" if the request exceeds capacity."##,
        "Use the same three-way comparison as in the lesson, but compare the parameters instead of a secret number.",
        r##"fn compare_capacity(requested: u32, capacity: u32) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn compare_capacity(requested: u32, capacity: u32) -> &'static str { match requested.cmp(&capacity) { std::cmp::Ordering::Less => "space", std::cmp::Ordering::Equal => "full", std::cmp::Ordering::Greater => "overflow" } }"##,
        [
            r##"assert_eq!(compare_capacity(3, 5), "space");"##,
            r##"assert_eq!(compare_capacity(20, 20), "full");"##,
            r##"assert_eq!(compare_capacity(21, 20), "overflow");"##,
            r##"assert_eq!(compare_capacity(0, 0), "full");"##,
        ],
    ),
    practice!(
        "rb_c3e01_challenge_track_stock",
        "rb_c3e01",
        "Update a stock count",
        "Implement fn stock_after(initial: i32, arrived: i32, shipped: i32) -> i32. Start a mutable stock count at initial, add the arriving stock, then subtract what shipped. Return the result.",
        "Reassign one binding twice; you do not need to declare a second binding with let.",
        r##"fn stock_after(initial: i32, arrived: i32, shipped: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn stock_after(initial: i32, arrived: i32, shipped: i32) -> i32 { let mut stock = initial; stock += arrived; stock -= shipped; stock }",
        [
            "assert_eq!(stock_after(12, 4, 9), 7);",
            "assert_eq!(stock_after(6, 3, 0), 9);",
            "assert_eq!(stock_after(1, 1, 2), 0);",
        ],
    ),
    practice!(
        "rb_c3e01_constants_challenge_seconds",
        "rb_c3e01_constants",
        "Set a fixed conversion",
        "Declare a top-level const SECONDS_PER_MINUTE: u32 and implement fn to_seconds(minutes: u32) -> u32. Multiply by the constant. The inputs and results fit in u32.",
        "A constant declaration needs an explicit type. The checker calls the function and reads the constant.",
        r##"fn to_seconds(minutes: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "const SECONDS_PER_MINUTE: u32 = 60; fn to_seconds(minutes: u32) -> u32 { minutes * SECONDS_PER_MINUTE }",
        [
            "let unit: u32 = SECONDS_PER_MINUTE; assert_eq!(unit, 60);",
            "assert_eq!(to_seconds(0), 0);",
            "assert_eq!(to_seconds(2), 120);",
            "assert_eq!(to_seconds(13), 780);",
        ],
    ),
    practice!(
        "rb_c3e01_shadowing_challenge_parsing_zone",
        "rb_c3e01_shadowing",
        "Turn a label into a number",
        "Implement fn zone_number(label: &str) -> u32. Trim the text and parse it as a u32. Shadow label when its type changes from text to number. Every input is a valid number after trimming.",
        "Use a fresh let with the same name, not a mutable assignment. Give parse an explicit result type if needed.",
        r##"fn zone_number(label: &str) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn zone_number(label: &str) -> u32 { let label: u32 = label.trim().parse().unwrap(); label }",
        [
            r##"assert_eq!(zone_number(" 42 "), 42);"##,
            r##"assert_eq!(zone_number("\t0007\n"), 7);"##,
            r##"assert_eq!(zone_number("0"), 0);"##,
        ],
    ),
    practice!(
        "rb_c3e02_challenge_type_width",
        "rb_c3e02",
        "Widen a passenger count",
        "Implement fn combined_count(a: u8, b: u8) -> u16. Add the counts without overflow. Either count may be as high as 255.",
        "Convert both operands before doing the addition. Widening only the sum is too late.",
        r##"fn combined_count(a: u8, b: u8) -> u16 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn combined_count(a: u8, b: u8) -> u16 { u16::from(a) + u16::from(b) }",
        [
            "assert_eq!(combined_count(255, 255), 510);",
            "assert_eq!(combined_count(200, 72), 272);",
            "assert_eq!(combined_count(2, 5), 7);",
        ],
    ),
    practice!(
        "rb_c3e02_floats_challenge_average",
        "rb_c3e02_floats",
        "Keep the fractional part",
        "Implement fn average(a: f64, b: f64) -> f64. Return the mean of two readings without rounding to an integer. Test values are small finite numbers.",
        "Use a floating-point divisor. The middle of 1 and 2 is 1.5.",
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
        ],
    ),
    practice!(
        "rb_c3e02_operations_challenge_leftover",
        "rb_c3e02_operations",
        "Find the unpacked items",
        "Implement fn leftover(count: u32, box_size: u32) -> u32. Return the items that won't fill a box. box_size is always positive.",
        "The desired output is the remainder, not the quotient.",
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
        ],
    ),
    practice!(
        "rb_c3e02_booleans_chars_challenge_allowed",
        "rb_c3e02_booleans_chars",
        "Read a clearance signal",
        "Implement fn allowed(seal: char, verified: bool) -> bool. Clearance is granted only if the seal is the character G and the verification flag is true.",
        "A character literal uses single quotes. Both conditions must hold.",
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
        ],
    ),
    practice!(
        "rb_c3e02_tuples_challenge_dimensions",
        "rb_c3e02_tuples",
        "Swap a pair of dimensions",
        "Implement fn rotate(size: (u16, u16)) -> (u16, u16). The input is (width, height); the output must flip them. For example, (2, 4) becomes (4, 2).",
        "Destructure the tuple into two named bindings or use .0 and .1.",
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
        ],
    ),
    practice!(
        "rb_c3e02_arrays_challenge_outer_pair",
        "rb_c3e02_arrays",
        "Read the outer readings",
        "Implement fn outer_pair(readings: [i32; 4]) -> (i32, i32). Return the first and last readings as a pair. Do not sum or sort the array.",
        "Array indices start at zero. Find the final index for an array of exactly four elements.",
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
        ],
    ),
    practice!(
        "rb_c3e03_challenge_in_order",
        "rb_c3e03",
        "Hand off two arguments",
        "Implement fn forward(row: u32, column: u32) -> u32. It should return encode(row, column). The checker supplies encode, which expects row first; don't define encode yourself. You can check your answer without a main function.",
        "Pay attention to the order because both arguments have the same type.",
        r##"fn forward(row: u32, column: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "fn encode(row: u32, column: u32) -> u32 { row * 101 + column }",
        "fn forward(row: u32, column: u32) -> u32 { encode(row, column) }",
        [
            "assert_eq!(forward(2, 7), encode(2, 7));",
            "assert_eq!(forward(4, 1), encode(4, 1));",
            "assert_eq!(forward(0, 6), encode(0, 6));",
        ],
    ),
    practice!(
        "rb_c3e03_block_value_challenge_scoped_subtotal",
        "rb_c3e03_block_value",
        "Compute a block subtotal",
        "Implement fn subtotal(unit: i32, count: i32) -> i32. Inside a block, bind the subtotal to unit times count and use it as the block's value. Return that value. Test values fit in i32.",
        "The final expression inside the block needs no semicolon; adding one changes the block's result to ().",
        r##"fn subtotal(unit: i32, count: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn subtotal(unit: i32, count: i32) -> i32 { let result = { let price = unit * count; price }; result }",
        [
            "assert_eq!(subtotal(3, 7), 21);",
            "assert_eq!(subtotal(8, 0), 0);",
            "assert_eq!(subtotal(4, 5), 20);",
        ],
    ),
    practice!(
        "rb_c3e05_challenge_delivery_fee",
        "rb_c3e05",
        "Charge only below the threshold",
        "Implement fn delivery_fee(order_value: u32, minimum: u32) -> u32. Charge 12 when the order is below the minimum and 0 otherwise.",
        "Check a value exactly equal to minimum; it needs to qualify.",
        r##"fn delivery_fee(order_value: u32, minimum: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn delivery_fee(order_value: u32, minimum: u32) -> u32 { if order_value < minimum { 12 } else { 0 } }",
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
        r##"Implement fn priority(minutes: i32) -> &'static str. Return "late" for negative minutes, "now" from 0 through 10, and "later" otherwise."##,
        "A negative number is also below 11, so the late test must run before the broader test.",
        r##"fn priority(minutes: i32) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn priority(minutes: i32) -> &'static str { if minutes < 0 { "late" } else if minutes <= 10 { "now" } else { "later" } }"##,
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
        "Implement fn signed_count(units: i32, outgoing: bool) -> i32. Bind the result of an if expression to a variable: use negative units for outgoing and positive units otherwise. units is always nonnegative.",
        "Both branches must evaluate to the same type. Leave off the semicolon on each branch's last expression.",
        r##"fn signed_count(units: i32, outgoing: bool) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn signed_count(units: i32, outgoing: bool) -> i32 { let delta = if outgoing { -units } else { units }; delta }",
        [
            "assert_eq!(signed_count(7, true), -7);",
            "assert_eq!(signed_count(4, false), 4);",
            "assert_eq!(signed_count(0, true), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_loop_value_challenge_smallest_power",
        "rb_c3e05_loop_value",
        "Stop at the first big enough power",
        "Implement fn first_power_at_least(target: u32) -> u32. Start at 1, then double until the value is at least target. Use break with the resulting value. target is at most 1,000,000.",
        "Check the condition before doubling, so a target of 1 returns 1.",
        r##"fn first_power_at_least(target: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn first_power_at_least(target: u32) -> u32 { let mut value = 1; loop { if value >= target { break value; } value *= 2; } }",
        [
            "assert_eq!(first_power_at_least(1), 1);",
            "assert_eq!(first_power_at_least(17), 32);",
            "assert_eq!(first_power_at_least(32), 32);",
            "assert_eq!(first_power_at_least(0), 1);",
        ],
    ),
    practice!(
        "rb_c3e05_while_challenge_batches",
        "rb_c3e05_while",
        "Count full batches",
        "Implement fn full_batches(items: u32, size: u32) -> u32 with a while loop. Count how many times a full batch of size can be removed. size is positive, and inputs are small.",
        "Keep the remaining items and batch count in separate mutable bindings. Stop before subtraction would underflow.",
        r##"fn full_batches(items: u32, size: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn full_batches(mut items: u32, size: u32) -> u32 { let mut batches = 0; while items >= size { items -= size; batches += 1; } batches }",
        [
            "assert_eq!(full_batches(13, 3), 4);",
            "assert_eq!(full_batches(12, 4), 3);",
            "assert_eq!(full_batches(2, 4), 0);",
        ],
    ),
    practice!(
        "rb_c3e05_array_challenge_count_cold",
        "rb_c3e05_array",
        "Count readings below zero",
        "Implement fn below_freezing(readings: [i32; 5]) -> u32. Visit each reading in a for loop and count the negative ones. Zero is not negative.",
        "Use one mutable count and update it only when the comparison is true.",
        r##"fn below_freezing(readings: [i32; 5]) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn below_freezing(readings: [i32; 5]) -> u32 { let mut count = 0; for reading in readings { if reading < 0 { count += 1; } } count }",
        [
            "assert_eq!(below_freezing([-1, 2, 3, 0, -2]), 2);",
            "assert_eq!(below_freezing([0; 5]), 0);",
            "assert_eq!(below_freezing([-8; 5]), 5);",
        ],
    ),
    practice!(
        "rb_c3e05_range_challenge_reverse_digits",
        "rb_c3e05_range",
        "Build a numeric countdown",
        "Implement fn countdown(start: u32) -> u32. Use a reversed range to pack the digits from start down to 1 into a number. For example, 4 returns 4321. Inputs are 0–9; 0 returns 0.",
        "Use an inclusive range. To append a digit, multiply the accumulated number by 10 first.",
        r##"fn countdown(start: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn countdown(start: u32) -> u32 { let mut result = 0; for digit in (1..=start).rev() { result = 10 * result + digit; } result }",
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
        "Implement fn use_in_block(label: String) -> usize. Move label into a new binding inside a block, and return the new owner's byte length from the block. Don't clone.",
        "Assignment into the inner binding moves the String. Return a length, not the original String.",
        r##"fn use_in_block(label: String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn use_in_block(label: String) -> usize { let length = { let inner = label; inner.len() }; length }",
        [
            r##"assert_eq!(use_in_block(String::from("gate")), 4);"##,
            "assert_eq!(use_in_block(String::new()), 0);",
            r##"assert_eq!(use_in_block(String::from("é")), 2);"##,
        ],
    ),
    practice!(
        "rb_c4e01_string_challenge_extend_label",
        "rb_c4e01_string",
        "Extend the owned text",
        "Implement fn append_suffix(label: String, suffix: &str) -> String. Append the supplied suffix to the owned label and return it. Do not add a space unless suffix includes one.",
        "Take the String into a mutable binding and use push_str.",
        r##"fn append_suffix(label: String, suffix: &str) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn append_suffix(mut label: String, suffix: &str) -> String { label.push_str(suffix); label }",
        [
            r##"assert_eq!(append_suffix("Gate".into(), " C5"), "Gate C5");"##,
            r##"assert_eq!(append_suffix("A".into(), ""), "A");"##,
            r##"assert_eq!(append_suffix("".into(), "é"), "é");"##,
        ],
    ),
    practice!(
        "rb_c4e01_clone_challenge_keep_both",
        "rb_c4e01_clone",
        "Keep the original and edit the copy",
        "Implement fn copy_with_suffix(label: String, suffix: &str) -> (String, String). Return the unmodified label and a separate copy with suffix appended, in that order.",
        "Clone before editing so the original can still be returned.",
        r##"fn copy_with_suffix(label: String, suffix: &str) -> (String, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn copy_with_suffix(label: String, suffix: &str) -> (String, String) { let mut copy = label.clone(); copy.push_str(suffix); (label, copy) }",
        [
            r##"assert_eq!(copy_with_suffix("A".into(), "!"), (String::from("A"), String::from("A!")));"##,
            r##"assert_eq!(copy_with_suffix("Gate ".into(), "3"), (String::from("Gate "), String::from("Gate 3")));"##,
            r##"assert_eq!(copy_with_suffix("".into(), ""), (String::new(), String::new()));"##,
        ],
    ),
    practice!(
        "rb_c4e01_copy_challenge_edit_copy",
        "rb_c4e01_copy",
        "Change only the copied count",
        "Implement fn count_pair(count: u16, extra: u16) -> (u16, u16). Copy count into a mutable binding, add extra to the copy, and return (original, updated). The sum fits in u16.",
        "u16 implements Copy, so both bindings remain usable after assignment.",
        r##"fn count_pair(count: u16, extra: u16) -> (u16, u16) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn count_pair(count: u16, extra: u16) -> (u16, u16) { let mut next = count; next += extra; (count, next) }",
        [
            "assert_eq!(count_pair(5, 3), (5, 8));",
            "assert_eq!(count_pair(7, 0), (7, 7));",
            "assert_eq!(count_pair(0, 19), (0, 19));",
        ],
    ),
    practice!(
        "rb_c4e01_functions_challenge_move_to_worker",
        "rb_c4e01_functions",
        "Transfer ownership to a worker",
        "Implement fn handoff(label: String) -> usize. Move the String into a separate helper with signature fn consume_label(label: String) -> usize, which returns its byte length. Do not clone.",
        "The callee owns the String after the call, so get the length in the callee.",
        r##"fn handoff(label: String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn handoff(label: String) -> usize { consume_label(label) } fn consume_label(label: String) -> usize { label.len() }",
        [
            r##"assert_eq!(handoff("desk".into()), 4);"##,
            r##"assert_eq!(handoff("".into()), 0);"##,
            r##"assert_eq!(consume_label("é".into()), 2);"##,
        ],
    ),
    practice!(
        "rb_c4e01_returns_challenge_round_trip",
        "rb_c4e01_returns",
        "Send text out and get it back",
        "Implement fn mark(label: String) -> String by calling fn finalize(label: String) -> String. Have finalize take ownership, append one !, and return the String to its caller.",
        "Pass the String by value in both directions. No clone is necessary.",
        r##"fn mark(label: String) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn mark(label: String) -> String { finalize(label) } fn finalize(mut label: String) -> String { label.push('!'); label }",
        [
            r##"assert_eq!(mark("Gate".into()), "Gate!");"##,
            r##"assert_eq!(mark("".into()), "!");"##,
            r##"assert_eq!(finalize("Wow!".into()), "Wow!!");"##,
        ],
    ),
    practice!(
        "rb_c4e01_tuple_challenge_return_two",
        "rb_c4e01_tuple",
        "Return a label and its measured size",
        "Implement fn stamp(label: String) -> (String, usize). Return the original owned label and its byte length, in that order. Don't clone.",
        "Measure before putting the String into the tuple. Once moved, the old binding can't be used.",
        r##"fn stamp(label: String) -> (String, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn stamp(label: String) -> (String, usize) { let bytes = label.len(); (label, bytes) }",
        [
            r##"assert_eq!(stamp("seat".into()), (String::from("seat"), 4));"##,
            r##"assert_eq!(stamp("".into()), (String::new(), 0));"##,
            r##"assert_eq!(stamp("é".into()), (String::from("é"), 2));"##,
        ],
    ),
    practice!(
        "rb_c4e02_challenge_shared_reads",
        "rb_c4e02",
        "Read without taking ownership",
        "Implement fn both_lengths(a: &String, b: &String) -> usize. Return the sum of their byte lengths. The caller should be able to pass the same String twice and still use it afterward.",
        "Read through each shared reference with len; there is no need to clone or mutate. Later lessons cover accepting &str instead.",
        r##"fn both_lengths(a: &String, b: &String) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn both_lengths(a: &String, b: &String) -> usize { a.len() + b.len() }",
        [
            r##"let a = String::from("desk"); assert_eq!(both_lengths(&a, &a), 8); assert_eq!(a, "desk");"##,
            r##"assert_eq!(both_lengths(&String::from("é"), &String::new()), 2);"##,
            "assert_eq!(both_lengths(&String::new(), &String::new()), 0);",
        ],
    ),
    practice!(
        "rb_c4e02_mut_challenge_mark_in_place",
        "rb_c4e02_mut",
        "Update the caller's label",
        "Implement fn mark_in_place(label: &mut String, mark: char). Append mark to the existing String through the reference; return nothing.",
        "Call push using the mutable reference. The caller can inspect the original String after the call.",
        r##"fn mark_in_place(label: &mut String, mark: char) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn mark_in_place(label: &mut String, mark: char) { label.push(mark); }",
        [
            r##"let mut s = String::from("A"); let _: () = mark_in_place(&mut s, '!'); assert_eq!(s, "A!");"##,
            r##"let mut s = String::new(); mark_in_place(&mut s, 'é'); assert_eq!(s, "é");"##,
            r##"let mut s = String::from("go"); mark_in_place(&mut s, ' '); assert_eq!(s, "go ");"##,
        ],
    ),
    practice!(
        "rb_c4e02_last_use_challenge_observe_then_write",
        "rb_c4e02_last_use",
        "Measure, then change the same text",
        "Implement fn note_growth(label: &mut String, suffix: &str) -> (usize, usize). Take a shared borrow to read the original byte length. After its last use, append suffix through the mutable reference, and return the before and after lengths.",
        "Save the first length as a number before the write; you won't need the shared reference again.",
        r##"fn note_growth(label: &mut String, suffix: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn note_growth(label: &mut String, suffix: &str) -> (usize, usize) { let shared = &*label; let before = shared.len(); label.push_str(suffix); (before, label.len()) }",
        [
            r##"let mut text = String::from("A"); assert_eq!(note_growth(&mut text, "BC"), (1, 3)); assert_eq!(text, "ABC");"##,
            r##"let mut text = String::new(); assert_eq!(note_growth(&mut text, "é"), (0, 2)); assert_eq!(text, "é");"##,
            r##"let mut text = String::from("ok"); assert_eq!(note_growth(&mut text, ""), (2, 2));"##,
        ],
    ),
    practice!(
        "rb_c4e03_challenge_label_prefix",
        "rb_c4e03",
        "Borrow the part before a dash",
        "Implement fn before_dash(label: &String) -> &str. Return a borrowed slice before the first ASCII dash. Without a dash return the whole label. Labels may be Unicode.",
        "Look for the dash in as_bytes(). The matching byte index is safe to slice because the dash is ASCII.",
        r##"fn before_dash(label: &String) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn before_dash(label: &String) -> &str { for (i, &b) in label.as_bytes().iter().enumerate() { if b == b'-' { return &label[..i]; } } &label[..] }",
        [
            r##"assert_eq!(before_dash(&String::from("G7-Cairo")), "G7");"##,
            r##"assert_eq!(before_dash(&String::from("é-X-Y")), "é");"##,
            r##"assert_eq!(before_dash(&String::from("solo")), "solo");"##,
            r##"assert_eq!(before_dash(&String::from("-start")), "");"##,
        ],
    ),
    practice!(
        "rb_c4e03_parameters_challenge_slice_flexible",
        "rb_c4e03_parameters",
        "Accept borrowed text from two sources",
        "Implement fn label_length(label: &str) -> usize. It must work with a string literal, a borrowed String, and a slice from a String. Return its byte length.",
        "Use the &str parameter as-is. A caller need not allocate a new String for any of the three inputs.",
        r##"fn label_length(label: &str) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn label_length(label: &str) -> usize { label.len() }",
        [
            r##"assert_eq!(label_length("Gate"), 4);"##,
            r##"let s = String::from("Café"); assert_eq!(label_length(&s), 5);"##,
            r##"let s = String::from("ABC"); assert_eq!(label_length(&s[1..]), 2);"##,
        ],
    ),
    practice!(
        "rb_c4e03_array_challenge_middle_slice",
        "rb_c4e03_array",
        "Borrow just the inner readings",
        "Implement fn middle(readings: &[i32; 5]) -> &[i32]. Return a slice of the three middle elements, with no copying.",
        "A slice range includes its start and excludes its end.",
        r##"fn middle(readings: &[i32; 5]) -> &[i32] {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn middle(readings: &[i32; 5]) -> &[i32] { &readings[1..4] }",
        [
            "assert_eq!(middle(&[9, 2, 4, 7, 0]), &[2, 4, 7]);",
            "assert_eq!(middle(&[0, -1, -2, -3, 4]), &[-1, -2, -3]);",
            "let a = [3, 8, 1, 8, 3]; assert_eq!(middle(&a).as_ptr(), a[1..].as_ptr());",
        ],
    ),
];
