//! Authored transfer exercises for Rust Book chapters 5 through 10.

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

pub(super) static CORE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_c5e01_challenge_badge",
        "rb_c5e01",
        "Build a check-in badge",
        "Define Badge with name: String and lane: u8. Build and return it from badge; put travelers in lane 1 by default.",
        "Give each field its own name and type; move the supplied String into name.",
        r##"fn badge(name: String) -> Badge {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct Badge { name: String, lane: u8 } fn badge(name: String) -> Badge { Badge { name, lane: 1 } }",
        [
            r##"let b=badge("Mina".into()); assert_eq!((b.name,b.lane),("Mina".to_owned(),1))"##,
            r##"let b=badge(String::new()); assert_eq!(b.name,"")"##,
            r##"assert_eq!(badge("Ali".into()).lane,1);"##,
        ],
    ),
    practice!(
        "rb_c5e01_tuple_and_unit_challenge_dimensions",
        "rb_c5e01_tuple_and_unit",
        "Distinguish dimensions from a marker",
        "Define tuple struct Dimensions(u32, u32) and unit-like struct Ready. Return a Dimensions value with width and height reversed, plus the Ready marker.",
        "A tuple struct uses numbered fields; the unit-like value needs no parentheses.",
        r##"fn orient(input: Dimensions) -> (Dimensions, Ready) {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct Dimensions(u32,u32); struct Ready; fn orient(input:Dimensions)->(Dimensions,Ready){(Dimensions(input.1,input.0),Ready)}",
        [
            "let (Dimensions(w,h),Ready)=orient(Dimensions(3,8)); assert_eq!((w,h),(8,3))",
            "let (Dimensions(w,h),_)=orient(Dimensions(0,1)); assert_eq!((w,h),(1,0))",
            "let (Dimensions(w,h),_)=orient(Dimensions(4,4)); assert_eq!((w,h),(4,4));",
        ],
    ),
    practice!(
        "rb_c5e02_challenge_canvas_area",
        "rb_c5e02",
        "Measure a canvas from one record",
        "Define Canvas with width and height fields of type u32. Implement area to compute the area without taking ownership. The product fits in u32.",
        "Have a single parameter of type &Canvas so a caller can measure twice without losing the value.",
        r##"fn area(canvas: &Canvas) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct Canvas{width:u32,height:u32} fn area(c:&Canvas)->u32{c.width*c.height}",
        [
            "let x=Canvas{width:3,height:7}; assert_eq!((area(&x),area(&x)),(21,21))",
            "assert_eq!(area(&Canvas{width:0,height:5}),0)",
            "assert_eq!(area(&Canvas{width:8,height:6}),48);",
        ],
    ),
    practice!(
        "rb_c5e03_challenge_locker",
        "rb_c5e03",
        "Give a locker its own operations",
        "Define Locker { used: u32, limit: u32 }. Add an associated function Locker::new(limit: u32) -> Self setting used to zero, and a method remaining(&self) -> u32. Assume used never exceeds limit.",
        "Put both in an impl Locker block. A constructor has no self parameter; remaining borrows self.",
        r##"impl Locker {
    // Add the declarations from the prompt.
}
"##,
        "",
        "struct Locker{used:u32,limit:u32} impl Locker { fn new(limit:u32)->Self{Self{used:0,limit}} fn remaining(&self)->u32{self.limit-self.used} }",
        [
            "let b=Locker::new(5); assert_eq!((b.used,b.remaining()),(0,5))",
            "assert_eq!(Locker{used:3,limit:8}.remaining(),5)",
            "assert_eq!(Locker{used:6,limit:6}.remaining(),0);",
        ],
    ),
    practice!(
        "rb_c6e01_challenge_stop_mode",
        "rb_c6e01",
        "Model two types of stop",
        "Define Stop with Metro(u8) and Shuttle(String) variants. Implement metro_stop to construct the Metro variant from the supplied stop number.",
        "The enum type and the variant are joined by double colons.",
        r##"fn metro_stop(number: u8) -> Stop {
    todo!("Replace this with your code");
}
"##,
        "",
        "enum Stop{Metro(u8),Shuttle(String)} fn metro_stop(n:u8)->Stop{Stop::Metro(n)}",
        [
            "assert!(matches!(metro_stop(12),Stop::Metro(12)))",
            "assert!(matches!(metro_stop(0),Stop::Metro(0)))",
            r##"let Stop::Shuttle(name)=Stop::Shuttle("West".to_owned()) else {panic!()}; assert_eq!(name,"West");"##,
        ],
    ),
    practice!(
        "rb_c6e01_messages_challenge_sensor_events",
        "rb_c6e01_messages",
        "Give events the data they need",
        "Define Event with variants Idle, Reading(i32), and Move { x: i32, y: i32 }. Implement move_by to construct the Move variant from x and y.",
        "Use the named fields in the Move variant so the caller can tell its coordinates apart.",
        r##"fn move_by(x: i32, y: i32) -> Event {
    todo!("Replace this with your code");
}
"##,
        "",
        "enum Event{Idle,Reading(i32),Move{x:i32,y:i32}} fn move_by(x:i32,y:i32)->Event{Event::Move{x,y}}",
        [
            "assert!(matches!(move_by(4,1),Event::Move{x:4,y:1}))",
            "assert!(matches!(move_by(-3,0),Event::Move{x:-3,y:0}))",
            "assert!(matches!(Event::Idle,Event::Idle)); assert!(matches!(Event::Reading(7),Event::Reading(7)));",
        ],
    ),
    practice!(
        "rb_c6e01_option_challenge_spare_slot",
        "rb_c6e01_option",
        "Represent a missing locker slot",
        "Implement spare so zero free places means no spare slot, otherwise return the count inside Some.",
        "The return type is Option<u8>; absence is None, not Some(0).",
        r##"fn spare(free: u8) -> Option<u8> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn spare(free:u8)->Option<u8>{if free==0{None}else{Some(free)}}",
        [
            "assert_eq!(spare(0),None)",
            "assert_eq!(spare(3),Some(3))",
            "assert_eq!(spare(255),Some(255));",
        ],
    ),
    practice!(
        "rb_c6e02_challenge_point_value",
        "rb_c6e02",
        "Assign points from an event",
        "Define Event with Idle, Pickup(u16), and Delivery(u16). Return 0 for Idle, the payload for Pickup, and twice the payload for Delivery. Use match. Values fit in u32.",
        "In the tuple-variant arm, name the payload inside parentheses and use it in the result.",
        r##"fn points(event: Event) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "enum Event{Idle,Pickup(u16),Delivery(u16)} fn points(event:Event)->u32{match event{Event::Idle=>0,Event::Pickup(n)=>u32::from(n),Event::Delivery(n)=>u32::from(n)*2}}",
        [
            "assert_eq!(points(Event::Idle),0)",
            "assert_eq!(points(Event::Pickup(14)),14)",
            "assert_eq!(points(Event::Delivery(40000)),80000);",
        ],
    ),
    practice!(
        "rb_c6e02_option_challenge_top_up",
        "rb_c6e02_option",
        "Preserve absence while topping up",
        "Use match to add two to a present reading and return None otherwise. Test inputs leave room for the addition.",
        "Bind n in the Some arm. Returning Some(0) for None would change what absence means.",
        r##"fn top_up(input: Option<i32>) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn top_up(input:Option<i32>)->Option<i32>{match input{Some(n)=>Some(n+2),None=>None}}",
        [
            "assert_eq!(top_up(None),None)",
            "assert_eq!(top_up(Some(0)),Some(2))",
            "assert_eq!(top_up(Some(-3)),Some(-1));",
        ],
    ),
    practice!(
        "rb_c6e02_fallback_challenge_fallback_band",
        "rb_c6e02_fallback",
        "Match special codes before a fallback",
        "Code 0 is pending and code 1 is ready. Every other u8 code is unknown. Use match and return those exact lowercase labels.",
        "Put an exhaustive wildcard at the end so the specific codes are checked first.",
        r##"fn state(code: u8) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn state(code:u8)->&'static str{match code{0=>"pending",1=>"ready",_=>"unknown"}}"##,
        [
            r##"assert_eq!(state(0),"pending")"##,
            r##"assert_eq!(state(1),"ready")"##,
            r##"assert_eq!(state(7),"unknown"); assert_eq!(state(255),"unknown");"##,
        ],
    ),
    practice!(
        "rb_c6e03_challenge_apply_bonus",
        "rb_c6e03",
        "Use one pattern without a full match",
        "Add the bonus to base only when a bonus is present. Use if let to bind the value. Negative bonuses are allowed; tests fit in i32.",
        "Begin with a mutable copy of base if you want to update it only in the matched branch.",
        r##"fn total(base: i32, bonus: Option<i32>) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn total(mut base:i32,bonus:Option<i32>)->i32{if let Some(n)=bonus{base+=n} base}",
        [
            "assert_eq!(total(7,None),7)",
            "assert_eq!(total(1,Some(8)),9)",
            "assert_eq!(total(5,Some(-2)),3);",
        ],
    ),
    practice!(
        "rb_c6e03_else_challenge_charge_or_default",
        "rb_c6e03_else",
        "Give the unmatched case its own behavior",
        "Use if let and else to return a present charge unchanged. If the charge is missing, return the given default instead. A present zero counts.",
        "Check the Option pattern, not the numeric value.",
        r##"fn charge(recorded: Option<u32>, default: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn charge(recorded:Option<u32>,default:u32)->u32{if let Some(n)=recorded{n}else{default}}",
        [
            "assert_eq!(charge(None,21),21)",
            "assert_eq!(charge(Some(0),19),0)",
            "assert_eq!(charge(Some(5),3),5);",
        ],
    ),
    practice!(
        "rb_c6e04_challenge_add_pair",
        "rb_c6e04",
        "Use let-else to keep a successful path flat",
        "Use let-else to unpack both readings if they are present, returning the sum as Some. If either reading is missing, return None immediately.",
        "Match the pair of Options in one pattern, and return from the else branch.",
        r##"fn sum_pair(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn sum_pair(a:Option<u32>,b:Option<u32>)->Option<u32>{let (Some(a),Some(b))=(a,b) else {return None}; Some(a+b)}",
        [
            "assert_eq!(sum_pair(Some(0),Some(3)),Some(3))",
            "assert_eq!(sum_pair(Some(8),None),None)",
            "assert_eq!(sum_pair(None,Some(8)),None); assert_eq!(sum_pair(Some(7),Some(9)),Some(16));",
        ],
    ),
    practice!(
        "rb_c7e02_restaurant_challenge_catalog",
        "rb_c7e02_restaurant",
        "Group internal and public module code",
        "In a module named catalog, define a private fee(n: u32) -> u32 returning n times 3. Expose pub total(n: u32) -> u32 in that same module; it adds a flat 2 to the fee.",
        "Keep the helper private. Code outside the module should be able to reach only catalog::total.",
        r##"mod catalog {
    // Add the declarations from the prompt.
}
"##,
        "",
        "mod catalog{fn fee(n:u32)->u32{n*3} pub fn total(n:u32)->u32{fee(n)+2}}",
        [
            "assert_eq!(catalog::total(0),2)",
            "assert_eq!(catalog::total(5),17)",
            "assert_eq!(catalog::total(8),26);",
        ],
    ),
    practice!(
        "rb_c7e03_challenge_sibling_path",
        "rb_c7e03",
        "Reach a helper through its parent module",
        "Create sibling modules storage and cart under shop. In storage expose pub reserved(total: u32) -> u32 returning total divided by 4. In cart expose pub active(total: u32) -> u32 returning the remainder after subtracting reserved. Use a relative path from cart to storage.",
        "From cart, super points up to shop. Use it to reach storage before calling reserved.",
        r##"mod shop {
    // Add the declarations from the prompt.
}
"##,
        "",
        "mod shop{mod storage{pub fn reserved(total:u32)->u32{total/4}} pub mod cart{pub fn active(total:u32)->u32{total-super::storage::reserved(total)}}}",
        [
            "assert_eq!(shop::cart::active(0),0)",
            "assert_eq!(shop::cart::active(8),6)",
            "assert_eq!(shop::cart::active(11),9);",
        ],
    ),
    practice!(
        "rb_c7e04_challenge_import_alias",
        "rb_c7e04",
        "Rename an imported helper",
        "The checker supplies catalog::lookup(u8) -> u16, which maps a code to a rate. Bring it into scope as rate with a top-level use alias, then call rate from bill to return units times the rate. Test products fit in u16.",
        "Use as to create a local name for an import. Don’t recreate the lookup.",
        r##"fn bill(code: u8, units: u16) -> u16 {
    todo!("Replace this with your code");
}
"##,
        "mod catalog { pub fn lookup(code: u8) -> u16 { 3 + u16::from(code) } }",
        "use catalog::lookup as rate; fn bill(code:u8,units:u16)->u16{units*rate(code)}",
        [
            "assert_eq!(bill(1,5),20)",
            "assert_eq!(bill(2,0),0)",
            "assert_eq!(bill(7,4),40); assert_eq!(rate(0),3);",
        ],
    ),
    practice!(
        "rb_c8e01_challenge_make_schedule",
        "rb_c8e01",
        "Grow a short vector",
        "Construct a vector with two supplied readings in order. If repeat is true, append the first reading once more. Return the vector.",
        "Start with two elements and use push only in the extra case.",
        r##"fn schedule(first: u32, second: u32, repeat: bool) -> Vec<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn schedule(first:u32,second:u32,repeat:bool)->Vec<u32>{let mut v=vec![first,second];if repeat{v.push(first)}v}",
        [
            "assert_eq!(schedule(3,7,false),vec![3,7])",
            "assert_eq!(schedule(3,7,true),vec![3,7,3])",
            "assert_eq!(schedule(0,0,true),vec![0,0,0]);",
        ],
    ),
    practice!(
        "rb_c8e01_get_challenge_safe_seat",
        "rb_c8e01_get",
        "Read by position without a panic",
        "Given a borrowed vector and a 1-based position, return the reading as Some or return None for zero and out-of-range positions.",
        "Treat zero separately before subtracting one. get gives you an Option containing a reference.",
        r##"fn seat_at(seats: &Vec<u16>, position: usize) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn seat_at(seats:&Vec<u16>,position:usize)->Option<u16>{if position==0{None}else{seats.get(position-1).copied()}}",
        [
            "assert_eq!(seat_at(&vec![12,34],2),Some(34))",
            "assert_eq!(seat_at(&vec![7],0),None)",
            "assert_eq!(seat_at(&vec![],1),None); assert_eq!(seat_at(&vec![7],2),None);",
        ],
    ),
    practice!(
        "rb_c8e01_iterate_challenge_floor",
        "rb_c8e01_iterate",
        "Raise low readings in place",
        "Using a mutable iteration, replace each reading below minimum with minimum. Other readings stay unchanged; return nothing.",
        "A mutable reference from the loop needs a dereference on the left of the assignment.",
        r##"fn raise_floor(readings: &mut Vec<i32>, minimum: i32) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn raise_floor(readings:&mut Vec<i32>,minimum:i32){for value in readings{if *value<minimum{*value=minimum;}}}",
        [
            "let mut v=vec![-1,4,8]; raise_floor(&mut v,4); assert_eq!(v,vec![4,4,8])",
            "let mut v=vec![]; raise_floor(&mut v,1); assert!(v.is_empty())",
            "let mut v=vec![5,1]; raise_floor(&mut v,0); assert_eq!(v,vec![5,1]);",
        ],
    ),
    practice!(
        "rb_c8e01_cells_challenge_aggregate_cells",
        "rb_c8e01_cells",
        "Read only the numeric cells",
        "Define Cell with Items(u16) and Label(String) variants. Return the total of the Items values in a vector. Ignore labels and leave the original vector usable.",
        "Match each cell through the shared borrow; add the numeric payload only in the Items case.",
        r##"fn item_total(cells: &Vec<Cell>) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "enum Cell{Items(u16),Label(String)} fn item_total(cells:&Vec<Cell>)->u32{let mut n=0;for cell in cells{if let Cell::Items(v)=cell{n+=u32::from(*v);}} n}",
        [
            r##"let v=vec![Cell::Items(3),Cell::Label("box".into()),Cell::Items(7)]; assert_eq!(item_total(&v),10); assert_eq!(v.len(),3)"##,
            r##"assert_eq!(item_total(&vec![Cell::Label("5".into())]),0)"##,
            "assert_eq!(item_total(&vec![Cell::Items(40000),Cell::Items(40000)]),80000);",
        ],
    ),
    practice!(
        "rb_c8e01_drop_challenge_inner_vec",
        "rb_c8e01_drop",
        "Carry a result out of a shorter scope",
        "Construct a temporary vector with a and b inside an expression block. Append b again, then return the sum of its three values from the block. Keep the vector scoped to that block. Inputs fit in i32.",
        "The last expression gives the block a number, so the caller doesn't need the vector.",
        r##"fn temporary_total(a: i32, b: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn temporary_total(a:i32,b:i32)->i32{{let mut v=Vec::new();v.push(a);v.push(b);v.push(b);v[0]+v[1]+v[2]}}",
        [
            "assert_eq!(temporary_total(1,7),15)",
            "assert_eq!(temporary_total(9,-3),3)",
            "assert_eq!(temporary_total(0,0),0);",
        ],
    ),
    practice!(
        "rb_c8e02_challenge_join_label",
        "rb_c8e02",
        "Grow an owned label",
        "Build a String from the supplied prefix. Append a single colon and then the supplied name, with no spaces added. Return the owned result.",
        "Use push for the char and push_str for the name slice.",
        r##"fn tag(prefix: &str, name: &str) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn tag(prefix:&str,name:&str)->String{let mut s=String::from(prefix);s.push(':');s.push_str(name);s}",
        [
            r##"assert_eq!(tag("zone","A"),"zone:A")"##,
            r##"assert_eq!(tag("",""),":")"##,
            r##"assert_eq!(tag("Café","Étage"),"Café:Étage");"##,
        ],
    ),
    practice!(
        "rb_c8e02_join_challenge_join_owned",
        "rb_c8e02_join",
        "Build a label without consuming inputs",
        "Take two owned strings and return their combined label separated by slash, then return both originals as the second and third tuple fields. Use format! to keep the originals usable.",
        "The formatting macro borrows values for display; adding a String on the left would move it.",
        r##"fn join_and_keep(left: String, right: String) -> (String, String, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn join_and_keep(left:String,right:String)->(String,String,String){(format!("{left}/{right}"),left,right)}"##,
        [
            r##"assert_eq!(join_and_keep("C".into(),"5".into()),("C/5".to_owned(),"C".to_owned(),"5".to_owned()))"##,
            r##"assert_eq!(join_and_keep("".into(),"A".into()).0,"/A")"##,
            r##"assert_eq!(join_and_keep("é".into(),"".into()).0,"é/");"##,
        ],
    ),
    practice!(
        "rb_c8e02_utf8_challenge_utf8_measure",
        "rb_c8e02_utf8",
        "Distinguish bytes from scalar values",
        "Return (byte_count, scalar_count) for any input. Count Unicode scalar values, not user-perceived characters or grapheme clusters.",
        "len reports bytes. chars walks Unicode scalar values; count tells you how many it yielded.",
        r##"fn lengths(text: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn lengths(text:&str)->(usize,usize){(text.len(),text.chars().count())}",
        [
            r##"assert_eq!(lengths("Gate"),(4,4))"##,
            r##"assert_eq!(lengths("é🦀"),(6,2))"##,
            r##"assert_eq!(lengths("e\u{301}"),(3,2)); assert_eq!(lengths(""),(0,0));"##,
        ],
    ),
    practice!(
        "rb_c8e03_challenge_rate_lookup",
        "rb_c8e03",
        "Look up a rate without building a key",
        "Given a borrowed map of named rates and a borrowed name, return the matching rate as Some, or None if it is missing.",
        "String keys can be looked up using &str. Copy the integer value out of the Option, not the key.",
        r##"fn lookup(rates: &std::collections::HashMap<String, u32>, name: &str) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn lookup(rates:&std::collections::HashMap<String,u32>,name:&str)->Option<u32>{rates.get(name).copied()}",
        [
            r##"let rates=std::collections::HashMap::from([("blue".to_owned(),7)]); assert_eq!(lookup(&rates,"blue"),Some(7))"##,
            r##"let rates=std::collections::HashMap::from([("blue".to_owned(),0)]); assert_eq!(lookup(&rates,"blue"),Some(0))"##,
            r##"assert_eq!(lookup(&std::collections::HashMap::new(),"none"),None);"##,
        ],
    ),
    practice!(
        "rb_c8e03_ownership_challenge_map_move",
        "rb_c8e03_ownership",
        "Move two owned strings into a map",
        "Create a map containing the supplied key and value. Move the Strings into it without cloning them; return the map.",
        "HashMap::insert takes the key and value by value, so the map can own both.",
        r##"fn pair(key: String, value: String) -> std::collections::HashMap<String, String> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn pair(key:String,value:String)->std::collections::HashMap<String,String>{let mut m=std::collections::HashMap::new();m.insert(key,value);m}",
        [
            r##"let m=pair("id".into(),"Z9".into()); assert_eq!(m["id"],"Z9")"##,
            r##"assert_eq!(pair("".into(),"empty".into())[""],"empty")"##,
            r##"assert_eq!(pair("A".into(),"B".into()).len(),1);"##,
        ],
    ),
    practice!(
        "rb_c8e03_entry_challenge_preserve_default",
        "rb_c8e03_entry",
        "Only initialize an absent count",
        "Use entry to insert the given default for an absent key; an existing value, including zero, must not change. Return the value now stored.",
        "or_insert returns a mutable reference to either the new entry or the one that was already there.",
        r##"fn ensure_count(counts: &mut std::collections::HashMap<String, u32>, key: String, default: u32) -> u32 {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn ensure_count(counts:&mut std::collections::HashMap<String,u32>,key:String,default:u32)->u32{*counts.entry(key).or_insert(default)}",
        [
            r##"let mut m=std::collections::HashMap::new(); assert_eq!(ensure_count(&mut m,"A".into(),5),5); assert_eq!(m["A"],5)"##,
            r##"let mut m=std::collections::HashMap::from([("A".to_owned(),0)]); assert_eq!(ensure_count(&mut m,"A".into(),9),0)"##,
            r##"let mut m=std::collections::HashMap::from([("B".to_owned(),7)]); assert_eq!(ensure_count(&mut m,"B".into(),9),7);"##,
        ],
    ),
    practice!(
        "rb_c8e03_count_challenge_count_initials",
        "rb_c8e03_count",
        "Group labels by their first character",
        "Return a map from the first Unicode scalar value of each nonempty label to the number of labels starting with it. Ignore empty labels, preserve case.",
        "chars().next() gives an Option. For each Some, get the entry with a default of zero and increment it.",
        r##"fn initials(labels: &[&str]) -> std::collections::HashMap<char, u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn initials(labels:&[&str])->std::collections::HashMap<char,u32>{let mut m=std::collections::HashMap::new();for label in labels{if let Some(c)=label.chars().next(){*m.entry(c).or_insert(0)+=1;}} m}",
        [
            r##"assert_eq!(initials(&["a","ab","B",""]),std::collections::HashMap::from([('a',2),('B',1)]))"##,
            "assert!(initials(&[]).is_empty())",
            r##"assert_eq!(initials(&["á","áb","A"]) [&'á'],2);"##,
        ],
    ),
    practice!(
        "rb_c9e01_challenge_detect_invariant",
        "rb_c9e01",
        "Fail loudly on an impossible index",
        "Implement lane_index for a lane numbered 1 through 4. Return the zero-based index for valid input, and panic with a useful message otherwise. Invalid input here is a programmer mistake.",
        "Check the valid range before subtracting one. Returning a fallback would hide the bug.",
        r##"fn lane_index(lane: u8) -> usize {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn lane_index(lane:u8)->usize{if !(1..=4).contains(&lane){panic!("lane must be 1 through 4")} usize::from(lane-1)}"##,
        [
            "assert_eq!(lane_index(1),0); assert_eq!(lane_index(4),3)",
            "fn bad(){lane_index(0);} assert!(std::panic::catch_unwind(bad).is_err())",
            "fn bad(){lane_index(5);} assert!(std::panic::catch_unwind(bad).is_err());",
        ],
    ),
    practice!(
        "rb_c9e02_challenge_read_optional",
        "rb_c9e02",
        "Treat only a missing file as optional",
        "Read the named file as text and return its contents in Ok. If it is missing, return Ok with an empty String. Propagate every other error unchanged.",
        "Match the result from std::fs::read_to_string. Check ErrorKind::NotFound rather than catching every error.",
        r##"fn read_optional(path: &std::path::Path) -> std::io::Result<String> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn read_optional(path:&std::path::Path)->std::io::Result<String>{match std::fs::read_to_string(path){Ok(text)=>Ok(text),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(String::new()),Err(e)=>Err(e)}}",
        [
            r##"let p=std::path::Path::new("missing-optional.txt"); assert_eq!(read_optional(p).unwrap(),"")"##,
            r##"let p=std::path::Path::new("present-optional.txt"); std::fs::write(p,"available\n").unwrap(); assert_eq!(read_optional(p).unwrap(),"available\n")"##,
            r##"let p=std::path::Path::new("invalid-optional.txt"); std::fs::write(p,[255]).unwrap(); assert_eq!(read_optional(p).unwrap_err().kind(),std::io::ErrorKind::InvalidData);"##,
        ],
    ),
    practice!(
        "rb_c9e02_propagate_challenge_required_count",
        "rb_c9e02_propagate",
        "Propagate errors before counting text",
        "Read the required file as UTF-8 and return its byte length. Return the original I/O error if reading fails. Use the question-mark operator.",
        "Once read_to_string succeeds, len() gets its byte count. The ? operator exits before len on an Err.",
        r##"fn required_bytes(path: &std::path::Path) -> std::io::Result<usize> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn required_bytes(p:&std::path::Path)->std::io::Result<usize>{let text=std::fs::read_to_string(p)?;Ok(text.len())}",
        [
            r##"let p=std::path::Path::new("required-bytes.txt");std::fs::write(p,"é!").unwrap();assert_eq!(required_bytes(p).unwrap(),3)"##,
            r##"let p=std::path::Path::new("missing-required.txt");assert_eq!(required_bytes(p).unwrap_err().kind(),std::io::ErrorKind::NotFound)"##,
            r##"let p=std::path::Path::new("invalid-required.txt");std::fs::write(p,[255]).unwrap();assert_eq!(required_bytes(p).unwrap_err().kind(),std::io::ErrorKind::InvalidData);"##,
        ],
    ),
    practice!(
        "rb_c9e02_option_challenge_weighted_first",
        "rb_c9e02_option",
        "Return early when a collection is empty",
        "Return the sum of the first and last readings, or None when there are no readings. Use ? on Option. For one reading, add that value twice; amounts fit in u32.",
        "Both first and last return options. Use ? before operating on the borrowed contents.",
        r##"fn edge_sum(values: &[u32]) -> Option<u32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn edge_sum(v:&[u32])->Option<u32>{let a=v.first()?;let b=v.last()?;Some(a+b)}",
        [
            "assert_eq!(edge_sum(&[]),None)",
            "assert_eq!(edge_sum(&[7]),Some(14))",
            "assert_eq!(edge_sum(&[8,1,5]),Some(13));",
        ],
    ),
    practice!(
        "rb_c9e02_boxed_challenge_read_quantity",
        "rb_c9e02_boxed",
        "Return two error types through one API",
        "Read a required file, trim its text, and parse it as u32. Use ? for both reading and parsing so either error reaches the caller as a boxed error.",
        "A Box<dyn Error> return can hold an I/O error or a parse error. Do not replace them with a fallback value.",
        r##"fn quantity(path: &std::path::Path) -> Result<u32, Box<dyn std::error::Error>> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn quantity(path:&std::path::Path)->Result<u32,Box<dyn std::error::Error>>{Ok(std::fs::read_to_string(path)?.trim().parse()?)}",
        [
            r##"let p=std::path::Path::new("valid-quantity.txt"); std::fs::write(p," 20\n").unwrap(); assert_eq!(quantity(p).unwrap(),20)"##,
            r##"let p=std::path::Path::new("invalid-quantity.txt"); std::fs::write(p,"hi").unwrap(); assert!(quantity(p).unwrap_err().is::<std::num::ParseIntError>())"##,
            r##"let p=std::path::Path::new("missing-quantity.txt"); assert!(quantity(p).unwrap_err().is::<std::io::Error>());"##,
        ],
    ),
    practice!(
        "rb_c9e03_challenge_shipped_ports",
        "rb_c9e03",
        "Justify expect on constants you control",
        r##"Define BASE_PORT: &str equal to "8080" and DEV_PORT: &str equal to "9000". Implement selected_port to parse the corresponding known-good constant with expect. Return DEV_PORT when dev is true and BASE_PORT otherwise."##,
        "Use the static string's known contents to justify expect with a message explaining the invariant. No caller text is parsed.",
        r##"fn selected_port(dev: bool) -> u16 {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"const BASE_PORT:&str="8080"; const DEV_PORT:&str="9000"; fn selected_port(dev:bool)->u16{let port=if dev{DEV_PORT}else{BASE_PORT};port.parse().expect("built-in ports are valid u16 values")}"##,
        [
            "assert_eq!(selected_port(false),8080)",
            "assert_eq!(selected_port(true),9000)",
            r##"assert_eq!((BASE_PORT,DEV_PORT),("8080","9000"));"##,
        ],
    ),
    practice!(
        "rb_c9e03_contract_challenge_private_rating",
        "rb_c9e03_contract",
        "Validate a rating at construction",
        "Under mod feedback, define pub Rating with one private u8 field. Implement pub Rating::new(value: u8) -> Option<Self> with valid values 1 through 5; expose pub value(&self) -> u8 so callers can read the verified value.",
        "Keep the field private so callers outside feedback cannot create a Rating without checking its range.",
        r##"mod feedback {
    // Add the declarations from the prompt.
}
"##,
        "",
        "mod feedback{pub struct Rating(u8);impl Rating{pub fn new(value:u8)->Option<Self>{if (1..=5).contains(&value){Some(Self(value))}else{None}} pub fn value(&self)->u8{self.0}}}",
        [
            "assert_eq!(feedback::Rating::new(1).unwrap().value(),1)",
            "assert_eq!(feedback::Rating::new(5).unwrap().value(),5)",
            "assert!(feedback::Rating::new(0).is_none()); assert!(feedback::Rating::new(6).is_none());",
        ],
    ),
    practice!(
        "rb_c10e01_challenge_minimum_nonempty",
        "rb_c10e01",
        "Find the minimum of an integer collection",
        "Return the smallest reading, or None if the slice is empty. Need not sort or change the input; use one pass.",
        "Seed the current smallest with the first reading rather than zero so all-positive and all-negative inputs both work.",
        r##"fn smallest(readings: &[i32]) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn smallest(values:&[i32])->Option<i32>{let mut best=*values.first()?;for &v in values{if v<best{best=v;}} Some(best)}",
        [
            "assert_eq!(smallest(&[]),None)",
            "assert_eq!(smallest(&[9,2,8]),Some(2))",
            "assert_eq!(smallest(&[-2,-9,-3]),Some(-9)); assert_eq!(smallest(&[11]),Some(11));",
        ],
    ),
    practice!(
        "rb_c10e02_challenge_generic_first_min",
        "rb_c10e02",
        "Find a minimum without copying elements",
        "Implement one generic minimum function for Ord values. Borrow the winning element, or return None for an empty slice. If two elements tie, keep the first.",
        "Ord is enough for comparison. The returned reference comes from an element in the borrowed slice.",
        r##"fn minimum<T: Ord>(values: &[T]) -> Option<&T> {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn minimum<T:Ord>(v:&[T])->Option<&T>{let mut best=v.first()?;for elem in v{if elem<best{best=elem;}} Some(best)}",
        [
            "let n=[2,-3,-3];assert!(std::ptr::eq(minimum(&n).unwrap(),&n[1]))",
            r##"let n=["b".to_owned(),"a".to_owned()];assert_eq!(minimum(&n).unwrap(),"a")"##,
            "assert_eq!(minimum::<u8>(&[]),None);",
        ],
    ),
    practice!(
        "rb_c10e02_point_challenge_generic_bounds",
        "rb_c10e02_point",
        "Store two endpoints of the same type",
        "Define a generic RangePair<T> with fields start and end, both T. Return the pair in reverse without knowing the endpoint type.",
        "Move the two T values out and into the reversed struct. No Clone or Copy bound is necessary.",
        r##"fn reverse<T>(pair: RangePair<T>) -> RangePair<T> {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct RangePair<T>{start:T,end:T} fn reverse<T>(p:RangePair<T>)->RangePair<T>{RangePair{start:p.end,end:p.start}}",
        [
            "let x=reverse(RangePair{start:3,end:7}); assert_eq!((x.start,x.end),(7,3))",
            r##"let x=reverse(RangePair{start:"West".to_owned(),end:"East".to_owned()}); assert_eq!((x.start,x.end),("East".to_owned(),"West".to_owned()))"##,
            "let x=reverse(RangePair{start:false,end:true});assert!(x.start&&!x.end);",
        ],
    ),
    practice!(
        "rb_c10e02_mixup_challenge_generic_left_right",
        "rb_c10e02_mixup",
        "Pick fields from differently typed records",
        "Define Pair<L, R> with left and right fields. Implement blend returning a Pair that keeps left from first and right from second, even when all four input field types differ.",
        "The output type parameters are exactly L and Y; don't clone either retained field.",
        r##"fn blend<L, R, X, Y>(first: Pair<L, R>, second: Pair<X, Y>) -> Pair<L, Y> {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct Pair<L,R>{left:L,right:R} fn blend<L,R,X,Y>(first:Pair<L,R>,second:Pair<X,Y>)->Pair<L,Y>{Pair{left:first.left,right:second.right}}",
        [
            r##"let x=blend(Pair{left:"A",right:0},Pair{left:false,right:2.5});assert_eq!((x.left,x.right),("A",2.5))"##,
            r##"let x=blend(Pair{left:String::from("L"),right:()},Pair{left:[0,1],right:8_u16});assert_eq!((x.left,x.right),("L".to_owned(),8))"##,
            "let x=blend(Pair{left:(),right:8},Pair{left:8,right:()});let _:Pair<(),()>=x;",
        ],
    ),
    practice!(
        "rb_c10e02_compile_challenge_generic_ticket_state",
        "rb_c10e02_compile",
        "Reuse one enum for differently typed states",
        "Define Probe<T> with Value(T) and Missing variants. Implement from_option<T> to turn Some into Value and None into Missing without knowing T.",
        "Choose the variant by matching the input; move the value into Probe::Value without cloning.",
        r##"fn from_option<T>(item: Option<T>) -> Probe<T> {
    todo!("Replace this with your code");
}
"##,
        "",
        "enum Probe<T>{Value(T),Missing} fn from_option<T>(v:Option<T>)->Probe<T>{match v{Some(x)=>Probe::Value(x),None=>Probe::Missing}}",
        [
            "assert!(matches!(from_option(Some(3_u64)),Probe::Value(3)))",
            r##"let Probe::Value(s)=from_option(Some("hi".to_owned())) else {panic!()};assert_eq!(s,"hi")"##,
            "assert!(matches!(from_option::<bool>(None),Probe::Missing));",
        ],
    ),
    practice!(
        "rb_c10e03_challenge_label_traits",
        "rb_c10e03",
        "Give two record types a shared label API",
        r##"Define trait Label with fn label(&self) -> String. Implement it for Flight { code: String } and Belt { number: u8 }. Return "Flight <code>" or "Belt <number>" respectively, replacing the angle-bracket part with the value."##,
        "Use an impl Label for block per type. Its method may format each type's fields differently.",
        r##"trait Label {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"trait Label{fn label(&self)->String;} struct Flight{code:String} struct Belt{number:u8} impl Label for Flight{fn label(&self)->String{format!("Flight {}",self.code)}} impl Label for Belt{fn label(&self)->String{format!("Belt {}",self.number)}}"##,
        [
            r##"assert_eq!(Flight{code:"CZ8".into()}.label(),"Flight CZ8")"##,
            r##"assert_eq!(Belt{number:15}.label(),"Belt 15")"##,
            r##"assert_eq!(Belt{number:0}.label(),"Belt 0");"##,
        ],
    ),
    practice!(
        "rb_c10e03_bounds_challenge_prefixed_display",
        "rb_c10e03_bounds",
        "Accept any type satisfying one trait bound",
        r##"Implement notice for a borrowed value of any type that implements Display. Return "Ready: " followed by the value's display representation."##,
        "Bound T with std::fmt::Display instead of singling out the tested types.",
        r##"fn notice<T: std::fmt::Display>(item: &T) -> String {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn notice<T:std::fmt::Display>(item:&T)->String{format!("Ready: {item}")}"##,
        [
            r##"assert_eq!(notice(&42),"Ready: 42")"##,
            r##"assert_eq!(notice(&"now"),"Ready: now")"##,
            r##"struct Mark;impl std::fmt::Display for Mark{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("OK")}} assert_eq!(notice(&Mark),"Ready: OK");"##,
        ],
    ),
    practice!(
        "rb_c10e03_return_challenge_display_notice",
        "rb_c10e03_return",
        "Return a value through a trait",
        r##"Implement status to return something implementing Display. Online displays exactly "online"; offline displays exactly "offline". Use the same concrete return type in both branches while keeping it hidden from callers."##,
        "Return-position impl Display hides one selected type, not two unrelated types. Both branch expressions can use the same string type.",
        r##"fn status(is_online: bool) -> impl std::fmt::Display {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn status(is_online:bool)->impl std::fmt::Display{if is_online{"online"}else{"offline"}}"##,
        [
            r##"assert_eq!(status(true).to_string(),"online")"##,
            r##"assert_eq!(status(false).to_string(),"offline")"##,
            r##"assert_eq!(format!("[{} / {}]",status(true),status(false)),"[online / offline]");"##,
        ],
    ),
    practice!(
        "rb_c10e03_conditional_challenge_render_only_display",
        "rb_c10e03_conditional",
        "Expose a method only for displayable pairs",
        r##"Define Pair<T> with fields a and b. Any T may be stored; define joined(&self) -> String only when T implements Display. It produces "a/b" with the two displayed values."##,
        "Place joined in impl<T: Display> Pair<T>. Don't put that restriction on the struct definition.",
        r##"impl<T: std::fmt::Display> Pair<T> {
    // Add the declarations from the prompt.
}
"##,
        "",
        r##"struct Pair<T>{a:T,b:T} impl<T:std::fmt::Display> Pair<T>{fn joined(&self)->String{format!("{}/{}",self.a,self.b)}}"##,
        [
            r##"assert_eq!(Pair{a:3,b:7}.joined(),"3/7")"##,
            r##"assert_eq!(Pair{a:"north",b:"south"}.joined(),"north/south")"##,
            r##"let _=Pair{a:vec![1],b:vec![2]}; assert_eq!(Pair{a:false,b:true}.joined(),"false/true");"##,
        ],
    ),
    practice!(
        "rb_c10e04_challenge_shorter_borrow",
        "rb_c10e04",
        "Return one of two borrowed labels",
        "Implement shorter returning the input with fewer bytes; on a tie return first. Give both input borrows and the returned borrow the same lifetime parameter.",
        "The returned reference might come from either argument. Use their shared lifetime rather than 'static.",
        r##"fn shorter<'a>(first: &'a str, second: &'a str) -> &'a str {
    todo!("Replace this with your code");
}
"##,
        "",
        "fn shorter<'a>(first:&'a str,second:&'a str)->&'a str{if first.len()<=second.len(){first}else{second}}",
        [
            r##"let a=String::from("left"); assert_eq!(shorter(&a,"longer"),"left")"##,
            r##"let b=String::from("é"); assert_eq!(shorter("long",&b),"é")"##,
            r##"assert_eq!(shorter("AA","BB"),"AA");"##,
        ],
    ),
    practice!(
        "rb_c10e04_excerpt_challenge_stored_borrow",
        "rb_c10e04_excerpt",
        "Store a borrowed label without allocating",
        "Define LabelRef<'a> with a field text: &'a str. Implement wrap to return a record borrowing the input directly. No String allocation or ownership transfer.",
        "The struct's lifetime names how long its borrowed field is valid. Reuse the lifetime in wrap's signature.",
        r##"fn wrap<'a>(text: &'a str) -> LabelRef<'a> {
    todo!("Replace this with your code");
}
"##,
        "",
        "struct LabelRef<'a>{text:&'a str} fn wrap<'a>(text:&'a str)->LabelRef<'a>{LabelRef{text}}",
        [
            r##"let s=String::from("desk"); let x=wrap(&s); assert!(std::ptr::eq(x.text,s.as_str()))"##,
            r##"assert_eq!(wrap("é").text,"é")"##,
            r##"let s=String::from("v1");assert_eq!(wrap(&s[1..]).text,"1");"##,
        ],
    ),
    practice!(
        "rb_c10e04_elision_challenge_elide_header",
        "rb_c10e04_elision",
        "Return a header with inferred lifetime",
        "Return the text before the first newline, or the whole input if it contains none. Return a borrowed slice and let Rust infer its lifetime from the single input borrow.",
        "A single reference input lets the compiler infer the output borrow. A newline byte index is safe to slice at.",
        r##"fn header(text: &str) -> &str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn header(s:&str)->&str{if let Some(n)=s.find('\n'){&s[..n]}else{s}}"##,
        [
            r##"let s=String::from("first\nsecond");assert_eq!(header(&s),"first")"##,
            r##"assert_eq!(header("\nsecond"),"")"##,
            r##"assert_eq!(header("é"),"é");"##,
        ],
    ),
    practice!(
        "rb_c10e04_methods_challenge_receiver_label",
        "rb_c10e04_methods",
        "Tie the output borrow to the receiver",
        "Define Tag<'a> with text: &'a str and a method prefer_own(&self, fallback: &str) -> &str that always returns self.text. Keep the fallback argument in the signature, but don't return it; its borrow may end sooner.",
        "With &self, the elision rule ties the returned reference to the receiver, not another reference parameter.",
        r##"impl<'a> Tag<'a> {
    // Add the declarations from the prompt.
}
"##,
        "",
        "struct Tag<'a>{text:&'a str} impl<'a> Tag<'a>{fn prefer_own(&self,_fallback:&str)->&str{self.text}}",
        [
            r##"let text="stable".to_owned();let tag=Tag{text:&text};let result;{let tmp=String::from("temporary");result=tag.prefer_own(&tmp);}assert_eq!(result,"stable")"##,
            r##"let t=Tag{text:""};assert_eq!(t.prefer_own("fallback"),"")"##,
            r##"let t=Tag{text:"é"};assert_eq!(t.prefer_own("x"),"é");"##,
        ],
    ),
    practice!(
        "rb_c10e04_static_challenge_static_severity",
        "rb_c10e04_static",
        "Return labels that outlive a block",
        r##"Return the exact string literal "urgent" when urgent is true and "routine" otherwise. Use the static lifetime in the signature."##,
        "String literals are valid for the program's lifetime. Don't create or leak a heap String for these constant labels.",
        r##"fn severity(urgent: bool) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn severity(urgent:bool)->&'static str{if urgent{"urgent"}else{"routine"}}"##,
        [
            r##"let s:&'static str=severity(true);assert_eq!(s,"urgent")"##,
            r##"assert_eq!(severity(false),"routine")"##,
            "let flag=false;let v=severity(flag);assert_eq!(v.len(),7);",
        ],
    ),
    practice!(
        "rb_c10e05_challenge_annotated_pick",
        "rb_c10e05",
        "Return a borrow and display a typed label",
        r##"Return a pair: the longer item in bytes (prefer a on ties) and an owned summary of an arbitrary Display label formatted as "Picked: <label>". The selected item must borrow a or b, not the label."##,
        "Keep lifetime 'a on the two candidate borrows and bound T with Display. Building the owned message doesn't borrow the label.",
        r##"fn pick<'a, T: std::fmt::Display>(a: &'a str, b: &'a str, label: T) -> (&'a str, String) {
    todo!("Replace this with your code");
}
"##,
        "",
        r##"fn pick<'a,T:std::fmt::Display>(a:&'a str,b:&'a str,label:T)->(&'a str,String){(if a.len()>=b.len(){a}else{b},format!("Picked: {label}"))}"##,
        [
            r##"let s=String::from("north"); assert_eq!(pick(&s,"go",8),("north","Picked: 8".to_owned()))"##,
            r##"let s=String::from("south"); assert_eq!(pick("go",&s,false),("south","Picked: false".to_owned()))"##,
            r##"assert_eq!(pick("AA","BB","tie"),("AA","Picked: tie".to_owned()));"##,
        ],
    ),
];
