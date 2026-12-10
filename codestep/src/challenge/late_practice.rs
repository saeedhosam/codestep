//! Authored transfer exercises for Rust Book chapters 17–21.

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

pub(super) static LATE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        r##"rb_c17e01_challenge"##,
        r##"rb_c17e01"##,
        r##"Calculate after awaiting"##,
        r##"Implement async fn adjusted(n: i32) -> i32. Await the provided async `base(n)`, then subtract 3 from its result."##,
        r##"Call `base(n).await` inside the async function. The async function call itself yields a future."##,
        r##"async fn adjusted(n: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
async fn base(n:i32)->i32 { n*2 }"##,
        r##"async fn adjusted(n: i32) -> i32 { base(n).await - 3 }"##,
        [
            r##"assert_eq!(finish(adjusted(8)), 13);"##,
            r##"assert_eq!(finish(adjusted(-4)), -11);"##,
            r##"assert_eq!(finish(adjusted(0)), -3);"##,
        ],
    ),
    practice!(
        r##"rb_c17e02_challenge"##,
        r##"rb_c17e02"##,
        r##"Normalize a fetched label"##,
        r##"Implement async fn clean(source: impl std::future::Future<Output = Option<String>>) -> Option<String>. Await the supplied future. Trim a present label; blank and missing results both become None."##,
        r##"The future is a stand-in for an I/O request: all of the text handling belongs after await."##,
        r##"async fn clean(source: impl std::future::Future<Output = Option<String>>) -> Option<String> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}"##,
        r##"async fn clean(source: impl std::future::Future<Output = Option<String>>) -> Option<String> { let text = source.await?; let trimmed = text.trim(); (!trimmed.is_empty()).then(|| trimmed.to_owned()) }"##,
        [
            r##"assert_eq!(finish(clean(std::future::ready(Some("  gate 7 ".into())))), Some("gate 7".into()));"##,
            r##"assert_eq!(finish(clean(std::future::ready(Some("  ".into())))), None);"##,
            r##"assert_eq!(finish(clean(std::future::ready(None))), None);"##,
        ],
    ),
    practice!(
        r##"rb_c17e03_challenge"##,
        r##"rb_c17e03"##,
        r##"Join two independent readings"##,
        r##"Implement async fn pair(left: impl Future<Output = i32>, right: impl Future<Output = i32>) -> (i32, i32). Use the supplied `join_pair(left, right)` helper to drive both futures to completion together. Preserve left/right order."##,
        r##"Await the future returned by `join_pair`; awaiting either input first can deadlock if it needs the other to be polled."##,
        r##"async fn pair(left: impl std::future::Future<Output = i32>, right: impl std::future::Future<Output = i32>) -> (i32, i32) {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
fn poll_once<F: std::future::Future>(future: std::pin::Pin<&mut F>) -> std::task::Poll<F::Output> {
  future.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
}
async fn join_pair<L: std::future::Future<Output=i32>,R:std::future::Future<Output=i32>>(left:L,right:R)->(i32,i32) {
 let mut l=std::pin::pin!(left); let mut r=std::pin::pin!(right); let mut lv=None; let mut rv=None;
 std::future::poll_fn(move |cx| {
   if lv.is_none() { if let std::task::Poll::Ready(v)=l.as_mut().poll(cx) {lv=Some(v);} }
   if rv.is_none() { if let std::task::Poll::Ready(v)=r.as_mut().poll(cx) {rv=Some(v);} }
   match (lv,rv) {(Some(l),Some(r))=>std::task::Poll::Ready((l,r)),_=>std::task::Poll::Pending}
 }).await
}"##,
        r##"async fn pair(left: impl std::future::Future<Output = i32>, right: impl std::future::Future<Output = i32>) -> (i32, i32) { join_pair(left, right).await }"##,
        [
            r##"assert_eq!(finish(pair(std::future::ready(2),std::future::ready(7))), (2,7));"##,
            r##"let flag=std::cell::Cell::new(false); let mut f=std::pin::pin!(pair(std::future::poll_fn(|_| if flag.get() { std::task::Poll::Ready(3) } else { std::task::Poll::Pending }), async {flag.set(true); 9})); assert!(poll_once(f.as_mut()).is_pending()); assert_eq!(poll_once(f.as_mut()), std::task::Poll::Ready((3,9)));"##,
        ],
    ),
    practice!(
        r##"rb_c17e03_channel_challenge"##,
        r##"rb_c17e03_channel"##,
        r##"Combine two producer messages"##,
        r##"Implement async fn sum_messages(left: impl Future<Output = Option<i32>>, right: impl Future<Output = Option<i32>>) -> i32. Join the two receivers using provided `collect_pair(left, right).await`; None means that producer closed without a value. Return the sum of received values."##,
        r##"The two receive futures should be driven together; use zero for either closed side."##,
        r##"async fn sum_messages(left: impl std::future::Future<Output = Option<i32>>, right: impl std::future::Future<Output = Option<i32>>) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
async fn collect_pair<L:std::future::Future<Output=Option<i32>>,R:std::future::Future<Output=Option<i32>>>(l:L,r:R)->(Option<i32>,Option<i32>) {
 let mut l=std::pin::pin!(l); let mut r=std::pin::pin!(r); let mut a=None; let mut b=None;
 std::future::poll_fn(move |cx| {
   if a.is_none() { if let std::task::Poll::Ready(x)=l.as_mut().poll(cx) {a=Some(x);} }
   if b.is_none() { if let std::task::Poll::Ready(x)=r.as_mut().poll(cx) {b=Some(x);} }
   if let (Some(a),Some(b))=(a,b) { std::task::Poll::Ready((a,b)) } else {std::task::Poll::Pending}
 }).await
}"##,
        r##"async fn sum_messages(left: impl std::future::Future<Output = Option<i32>>, right: impl std::future::Future<Output = Option<i32>>) -> i32 { let (left,right)=collect_pair(left,right).await; left.unwrap_or(0)+right.unwrap_or(0) }"##,
        [
            r##"use std::future::ready; assert_eq!(finish(sum_messages(ready(Some(9)), ready(Some(-2)))),7);"##,
            r##"use std::future::ready; assert_eq!(finish(sum_messages(ready(None),ready(Some(6)))),6); assert_eq!(finish(sum_messages(ready(None),ready(None))),0);"##,
        ],
    ),
    practice!(
        r##"rb_c17e04_challenge"##,
        r##"rb_c17e04"##,
        r##"Yield between work chunks"##,
        r##"Implement async fn chunk_sum(chunks: &[i32]) -> i32. Add each chunk, and await the supplied `yield_step()` once between each pair of chunks, never after the final one. An empty slice sums to zero."##,
        r##"Use the position with the slice length to tell whether another chunk remains. Yielding lets other work run."##,
        r##"async fn chunk_sum(chunks: &[i32]) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn poll_once<F: std::future::Future>(future: std::pin::Pin<&mut F>) -> std::task::Poll<F::Output> {
  future.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
}
fn delayed(value: i32) -> impl std::future::Future<Output=i32> {
  let mut waited=false;
  std::future::poll_fn(move |cx| { if waited { std::task::Poll::Ready(value) } else {
      waited=true; cx.waker().wake_by_ref(); std::task::Poll::Pending
  } })
}
async fn yield_step() { let _ = delayed(0).await; }"##,
        r##"async fn chunk_sum(chunks: &[i32]) -> i32 { let mut sum=0; for (i, &x) in chunks.iter().enumerate() {sum+=x; if i+1<chunks.len() {yield_step().await;}} sum }"##,
        [
            r##"let mut f=std::pin::pin!(chunk_sum(&[1,4,2])); assert!(poll_once(f.as_mut()).is_pending()); assert!(poll_once(f.as_mut()).is_pending()); assert_eq!(poll_once(f.as_mut()), std::task::Poll::Ready(7));"##,
            r##"assert_eq!(poll_once(std::pin::pin!(chunk_sum(&[]))), std::task::Poll::Ready(0));"##,
            r##"assert_eq!(poll_once(std::pin::pin!(chunk_sum(&[-4]))), std::task::Poll::Ready(-4));"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_challenge"##,
        r##"rb_c17e05"##,
        r##"Read the next valid reading"##,
        r##"Implement async fn next_valid(data: &mut std::collections::VecDeque<i32>) -> Option<i32>. Treat the provided `pull(data).await` as the next stream read. Return the first nonnegative value, or None after exhaustion. Leave later values unread."##,
        r##"Await one item at a time. Return as soon as an item meets the rule."##,
        r##"async fn next_valid(data: &mut std::collections::VecDeque<i32>) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
async fn pull(q:&mut std::collections::VecDeque<i32>)->Option<i32>{q.pop_front()}"##,
        r##"async fn next_valid(data: &mut std::collections::VecDeque<i32>) -> Option<i32> { while let Some(n)=pull(data).await {if n>=0 {return Some(n);}} None }"##,
        [
            r##"let mut q=[-3, 0, 8].into(); assert_eq!(finish(next_valid(&mut q)),Some(0)); assert_eq!(q.pop_front(),Some(8));"##,
            r##"let mut q=[-3,-1].into(); assert_eq!(finish(next_valid(&mut q)),None); assert!(q.is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_take_challenge"##,
        r##"rb_c17e05_take"##,
        r##"Stop collecting at a limit"##,
        r##"Implement async fn collect_at_most(data: &mut std::collections::VecDeque<i32>, limit: usize) -> Vec<i32>. Use `pull(data).await` to take at most limit items, stopping at exhaustion without reading an extra item."##,
        r##"Track the number of reads; a zero limit should not touch the source."##,
        r##"async fn collect_at_most(data: &mut std::collections::VecDeque<i32>, limit: usize) -> Vec<i32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
async fn pull(q:&mut std::collections::VecDeque<i32>)->Option<i32>{q.pop_front()}"##,
        r##"async fn collect_at_most(data: &mut std::collections::VecDeque<i32>, limit: usize) -> Vec<i32> { let mut out=Vec::new(); for _ in 0..limit { if let Some(n)=pull(data).await {out.push(n);} else {break;}} out }"##,
        [
            r##"let mut q=[2,4,6].into(); assert_eq!(finish(collect_at_most(&mut q,2)),vec![2,4]); assert_eq!(q.pop_front(),Some(6));"##,
            r##"let mut q=[8].into(); assert!(finish(collect_at_most(&mut q,0)).is_empty()); assert_eq!(finish(collect_at_most(&mut q,9)),vec![8]);"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_filter_challenge"##,
        r##"rb_c17e05_filter"##,
        r##"Filter by an async check"##,
        r##"Implement async fn allowed_ids(data: &mut std::collections::VecDeque<u32>) -> Vec<u32>. Read until `pull(data).await` returns None. Keep an ID only if `permit(id).await` is true. Preserve read order and duplicate IDs."##,
        r##"Await the predicate separately for each item, then push only the ones it permits."##,
        r##"async fn allowed_ids(data: &mut std::collections::VecDeque<u32>) -> Vec<u32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
  match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
    std::task::Poll::Ready(value) => value,
    std::task::Poll::Pending => panic!("expected ready fixture"),
  }
}
async fn pull(q:&mut std::collections::VecDeque<u32>)->Option<u32>{q.pop_front()}
async fn permit(n:u32)->bool { n==2||n==7 }"##,
        r##"async fn allowed_ids(data: &mut std::collections::VecDeque<u32>) -> Vec<u32> { let mut out=Vec::new(); while let Some(n)=pull(data).await {if permit(n).await {out.push(n)}} out }"##,
        [
            r##"let mut q=[4,7,2,2,9,11].into(); assert_eq!(finish(allowed_ids(&mut q)),vec![7,2,2]); assert!(q.is_empty());"##,
            r##"let mut q=[0,5,17].into(); assert!(finish(allowed_ids(&mut q)).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c17e06_challenge"##,
        r##"rb_c17e06"##,
        r##"Implement one poll step"##,
        r##"Implement `poll_tick(remaining, cx)` for a simple countdown future. If remaining is zero, return Ready(()). Otherwise decrement it, request a wake using the context, and return Pending. Do not wake on completion."##,
        r##"A Pending result does not cause automatic polling; use the provided context’s waker."##,
        r##"fn poll_tick(remaining: &mut u8, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
    todo!("Replace this with your code");
}
"##,
        r##"
struct Counter(std::sync::atomic::AtomicUsize);
impl std::task::Wake for Counter {fn wake(self:std::sync::Arc<Self>){self.0.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}}
fn counter_waker()->(std::task::Waker,std::sync::Arc<Counter>){let n=std::sync::Arc::new(Counter(0.into()));(std::task::Waker::from(n.clone()),n)}"##,
        r##"fn poll_tick(remaining: &mut u8, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> { if *remaining==0 {std::task::Poll::Ready(())} else {*remaining-=1;cx.waker().wake_by_ref();std::task::Poll::Pending} }"##,
        [
            r##"let (w,n)=counter_waker();let mut c=std::task::Context::from_waker(&w);let mut left=2; assert!(poll_tick(&mut left,&mut c).is_pending()); assert_eq!(left,1); assert!(poll_tick(&mut left,&mut c).is_pending()); assert_eq!(left,0); assert!(poll_tick(&mut left,&mut c).is_ready()); assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed),2);"##,
            r##"let (w,n)=counter_waker();let mut c=std::task::Context::from_waker(&w);let mut left=0; assert!(poll_tick(&mut left,&mut c).is_ready()); assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed),0);"##,
        ],
    ),
    practice!(
        r##"rb_c17e06_pinned_collection_challenge"##,
        r##"rb_c17e06_pinned_collection"##,
        r##"Poll pinned work as a group"##,
        r##"Implement fn ready_total(tasks: &mut [Pin<Box<dyn Future<Output = i32>>>], cx: &mut Context<'_>) -> i32. Poll each task exactly once. Sum Ready outputs; skip Pending. This is one sweep only, not an executor: do not repoll completed futures."##,
        r##"Use `task.as_mut().poll(cx)` to poll in place without moving the futures."##,
        r##"fn ready_total(tasks: &mut [std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>], cx: &mut std::task::Context<'_>) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"
#[allow(clippy::type_complexity)]
fn tasks()->Vec<std::pin::Pin<Box<dyn std::future::Future<Output=i32>>>>{
 vec![Box::pin(async {2}), Box::pin(delayed(100)), Box::pin(std::future::ready(-6))]
}
fn delayed(value: i32) -> impl std::future::Future<Output=i32> {
  let mut waited=false;
  std::future::poll_fn(move |cx| { if waited { std::task::Poll::Ready(value) } else {
      waited=true; cx.waker().wake_by_ref(); std::task::Poll::Pending
  } })
}"##,
        r##"fn ready_total(tasks: &mut [std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>], cx: &mut std::task::Context<'_>) -> i32 { let mut sum=0; for task in tasks {if let std::task::Poll::Ready(x) = task.as_mut().poll(cx) {sum+=x;}} sum }"##,
        [
            r##"let mut f=tasks(); let mut cx=std::task::Context::from_waker(std::task::Waker::noop()); assert_eq!(ready_total(&mut f,&mut cx),-4);"##,
            r##"let mut cx=std::task::Context::from_waker(std::task::Waker::noop()); assert_eq!(ready_total(&mut [],&mut cx),0);"##,
        ],
    ),
    practice!(
        r##"rb_c18e01_challenge"##,
        r##"rb_c18e01"##,
        r##"Keep the running average in sync"##,
        r##"Define `Readings` with private data, and implement new, push, pop and average. Average is None when empty. Otherwise return the cached average as `Some(f64)`. Inputs and totals fit in i64."##,
        r##"Keep a sum alongside a vector, update it on push/pop and compute the average from the current cached sum."##,
        r##"impl Readings {
    fn new() -> Self { todo!() }
    fn push(&mut self, x: i32) { todo!() }
    fn pop(&mut self) -> Option<i32> { todo!() }
    fn average(&self) -> Option<f64> { todo!() }
}
"##,
        r##"struct Readings { values: Vec<i32>, sum: i64 }"##,
        r##"impl Readings { fn new()->Self {Self {values:Vec::new(),sum:0}} fn push(&mut self,x:i32){self.values.push(x); self.sum+=i64::from(x);} fn pop(&mut self)->Option<i32>{let x=self.values.pop()?;self.sum-=i64::from(x);Some(x)} fn average(&self)->Option<f64>{if self.values.is_empty(){None}else{Some(self.sum as f64 / self.values.len() as f64)}} }"##,
        [
            r##"let mut r=Readings::new(); assert_eq!(r.average(),None); r.push(2); r.push(5); assert_eq!(r.average(),Some(3.5)); assert_eq!(r.pop(),Some(5)); assert_eq!(r.average(),Some(2.));"##,
            r##"let mut r=Readings::new(); assert_eq!(r.pop(),None); r.push(-3); r.push(1); assert_eq!(r.average(),Some(-1.)); r.pop(); r.pop(); assert_eq!(r.average(),None);"##,
        ],
    ),
    practice!(
        r##"rb_c18e01_trait_defaults_challenge"##,
        r##"rb_c18e01_trait_defaults"##,
        r##"Give summaries a useful default"##,
        r##"Implement `Report` with required `name(&self) -> &str` and default `summary(&self) -> String` returning `Report: ` followed by name. Implement it for the provided `Daily(&'static str)` and `Urgent(&'static str)`. Only Urgent should override summary, with `URGENT: ` followed by name."##,
        r##"Let Daily inherit the default; the trait’s default method can call a required method on self."##,
        r##"trait Report {
    fn name(&self) -> &str;
    fn summary(&self) -> String { todo!() }
}

impl Report for Daily {
    fn name(&self) -> &str { todo!() }
}

impl Report for Urgent {
    fn name(&self) -> &str { todo!() }
    fn summary(&self) -> String { todo!() }
}
"##,
        r##"struct Daily(&'static str); struct Urgent(&'static str);"##,
        r##"trait Report { fn name(&self)->&str; fn summary(&self)->String {format!("Report: {}",self.name())} } impl Report for Daily {fn name(&self)->&str{self.0}} impl Report for Urgent {fn name(&self)->&str{self.0} fn summary(&self)->String {format!("URGENT: {}",self.name())} }"##,
        [
            r##"assert_eq!(Daily("roster").summary(),"Report: roster"); assert_eq!(Daily("audit").summary(),"Report: audit");"##,
            r##"assert_eq!(Urgent("recall").summary(),"URGENT: recall");"##,
            r##"struct Other; impl Report for Other {fn name(&self)->&str{"other"}} assert_eq!(Other.summary(),"Report: other");"##,
        ],
    ),
    practice!(
        r##"rb_c18e02_challenge"##,
        r##"rb_c18e02"##,
        r##"Render unlike items together"##,
        r##"Implement fn render_all(items: &[Box<dyn Render>]) -> Vec<String>. Use the supplied Render trait’s `render` method for each element in order. The collection can contain unrelated implementing types."##,
        r##"The trait object lets you call the same method without testing which concrete type is inside."##,
        r##"fn render_all(items: &[Box<dyn Render>]) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##"trait Render { fn render(&self)->String; } struct Number(i32); struct Label(&'static str); impl Render for Number {fn render(&self)->String{format!("#{}",self.0)}} impl Render for Label {fn render(&self)->String{self.0.into()}}"##,
        r##"fn render_all(items: &[Box<dyn Render>]) -> Vec<String> { items.iter().map(|item| item.render()).collect() }"##,
        [
            r##"let items: Vec<Box<dyn Render>>=vec![Box::new(Number(8)),Box::new(Label("exit")),Box::new(Number(-1))];assert_eq!(render_all(&items),["#8","exit","#-1"]);"##,
            r##"assert!(render_all(&[]).is_empty());"##,
            r##"struct Other; impl Render for Other {fn render(&self)->String{"custom".into()}} assert_eq!(render_all(&[Box::new(Other)]),["custom"]);"##,
        ],
    ),
    practice!(
        r##"rb_c18e03_challenge"##,
        r##"rb_c18e03"##,
        r##"Gate publication behind a state object"##,
        r##"Implement `submit` and `approve` on the supplied `Record` holding `Box<dyn ReviewState>`. `ReviewState` has methods `submitted` and `approved`, each returning the next boxed state. Dispatch through the active state and replace it. The fixture state objects own the transition rules."##,
        r##"The record does not need to know which state is inside the box. Ask it for the next state and store the box returned."##,
        r##"impl Record {
    fn submit(&mut self) { todo!() }
    fn approve(&mut self) { todo!() }
}
"##,
        r##"trait ReviewState{fn submitted(&self)->Box<dyn ReviewState>;fn approved(&self)->Box<dyn ReviewState>;fn visible(&self)->bool{false}}
struct Record{state:Box<dyn ReviewState>}
struct Draft; struct Queued; struct Released;
impl ReviewState for Draft {fn submitted(&self)->Box<dyn ReviewState>{Box::new(Queued)} fn approved(&self)->Box<dyn ReviewState>{Box::new(Draft)}}
impl ReviewState for Queued {fn submitted(&self)->Box<dyn ReviewState>{Box::new(Queued)} fn approved(&self)->Box<dyn ReviewState>{Box::new(Released)}}
impl ReviewState for Released {fn submitted(&self)->Box<dyn ReviewState>{Box::new(Released)} fn approved(&self)->Box<dyn ReviewState>{Box::new(Released)} fn visible(&self)->bool{true}}"##,
        r##"impl Record { fn submit(&mut self) {self.state=self.state.submitted();} fn approve(&mut self) {self.state=self.state.approved();} }"##,
        [
            r##"let mut r=Record{state:Box::new(Draft)}; r.approve(); assert!(!r.state.visible()); r.submit(); assert!(!r.state.visible()); r.approve(); assert!(r.state.visible());"##,
            r##"let mut r=Record{state:Box::new(Queued)}; r.approve(); r.submit(); assert!(r.state.visible());"##,
        ],
    ),
    practice!(
        r##"rb_c18e03_typed_states_challenge"##,
        r##"rb_c18e03_typed_states"##,
        r##"Make unreviewed text unpublishable"##,
        r##"Implement `DraftCard::submit(self) -> ReviewCard` and `ReviewCard::approve(self) -> LiveCard` using the given tuple structs. Move the String without changing it. Each method belongs only to its starting type."##,
        r##"Consume self and move its one field into the next constructor."##,
        r##"impl DraftCard {
    fn submit(self) -> ReviewCard { todo!() }
}

impl ReviewCard {
    fn approve(self) -> LiveCard { todo!() }
}
"##,
        r##"struct DraftCard(String); struct ReviewCard(String); struct LiveCard(String);"##,
        r##"impl DraftCard { fn submit(self)->ReviewCard {ReviewCard(self.0)} } impl ReviewCard {fn approve(self)->LiveCard {LiveCard(self.0)} }"##,
        [
            r##"let live=DraftCard("boarding".into()).submit().approve(); assert_eq!(live.0,"boarding");"##,
            r##"assert_eq!(ReviewCard(String::new()).approve().0,"");"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_challenge"##,
        r##"rb_c19e01"##,
        r##"Unpack the dimensions"##,
        r##"Implement fn area(size: (u32, u32)) -> u32. Destructure width and height, then return their product. The product fits in u32."##,
        r##"A let binding can name both values at once."##,
        r##"fn area(size: (u32, u32)) -> u32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn area(size: (u32, u32)) -> u32 { let (width,height)=size; width*height }"##,
        [
            r##"assert_eq!(area((8,5)),40);"##,
            r##"assert_eq!(area((0,7)),0);"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_if_let_challenge"##,
        r##"rb_c19e01_if_let"##,
        r##"Use coupon if present"##,
        r##"Implement fn quoted(total: u32, discount: Option<u32>) -> u32. Subtract a present discount, flooring the result at 0. If no discount is present, keep total."##,
        r##"Use `if let Some(amount)` to handle the one variant that needs work. Saturating subtraction floors at zero."##,
        r##"fn quoted(total: u32, discount: Option<u32>) -> u32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn quoted(total: u32, discount: Option<u32>) -> u32 { if let Some(n)=discount{total.saturating_sub(n)}else{total} }"##,
        [
            r##"assert_eq!(quoted(100, Some(12)),88);"##,
            r##"assert_eq!(quoted(8,Some(9)),0);"##,
            r##"assert_eq!(quoted(70,None),70);"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_for_pattern_challenge"##,
        r##"rb_c19e01_for_pattern"##,
        r##"Find every priority row"##,
        r##"Implement fn priority_rows(rows: &[bool]) -> Vec<usize>. Return the zero-based indexes containing true, in ascending order."##,
        r##"`enumerate()` gives each loop iteration an index and a reference to the value."##,
        r##"fn priority_rows(rows: &[bool]) -> Vec<usize> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn priority_rows(rows: &[bool]) -> Vec<usize> { let mut out=Vec::new(); for (i, &priority) in rows.iter().enumerate(){if priority {out.push(i)}} out }"##,
        [
            r##"assert_eq!(priority_rows(&[false,true,false,true]),vec![1,3]);"##,
            r##"assert_eq!(priority_rows(&[true,true]),vec![0,1]); assert!(priority_rows(&[]).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_while_let_challenge"##,
        r##"rb_c19e01_while_let"##,
        r##"Drain queued messages"##,
        r##"Implement fn drain(rx: std::sync::mpsc::Receiver<String>) -> Vec<String>. Receive in order until all senders have disconnected and the queue is empty. The caller has already dropped the senders."##,
        r##"`recv` returns Ok for a message and Err at disconnect. `while let` can unpack every message until the first Err."##,
        r##"fn drain(rx: std::sync::mpsc::Receiver<String>) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn drain(rx: std::sync::mpsc::Receiver<String>) -> Vec<String> { let mut out=Vec::new();while let Ok(s)=rx.recv(){out.push(s)}out }"##,
        [
            r##"let (tx,rx)=std::sync::mpsc::channel();tx.send("one".into()).unwrap();tx.send("two".into()).unwrap();drop(tx);assert_eq!(drain(rx),["one","two"]);"##,
            r##"let (tx,rx)=std::sync::mpsc::channel();drop(tx);assert!(drain(rx).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_parameters_challenge"##,
        r##"rb_c19e01_parameters"##,
        r##"Compute a signed offset"##,
        r##"Implement fn delta(from: &(i32, i32), to: &(i32, i32)) -> (i32, i32). Return to minus from for each coordinate. Practice destructuring one or both parameters in the signature."##,
        r##"A tuple pattern can go where the argument name normally appears. Match the reference as well as the pair."##,
        r##"fn delta(&(x,y): &(i32, i32), &(a,b): &(i32,i32)) -> (i32,i32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn delta(&(x,y): &(i32, i32), &(a,b): &(i32,i32)) -> (i32,i32) { (a-x,b-y) }"##,
        [
            r##"assert_eq!(delta(&(2,-5),&(-3,7)),(-5,12));"##,
            r##"assert_eq!(delta(&(-4,-2),&(-4,-2)),(0,0));"##,
        ],
    ),
    practice!(
        r##"rb_c19e02_challenge"##,
        r##"rb_c19e02"##,
        r##"Handle the missing first item"##,
        r##"Implement fn front(labels: &[&str]) -> String. Return the first label as a String, or `empty` when the slice has no items. Practice a `let … else` with a slice pattern."##,
        r##"A nonempty slice pattern does not match an empty slice, so return early from its else branch."##,
        r##"fn front(labels: &[&str]) -> String {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn front(labels: &[&str]) -> String { let [first,..]=labels else {return "empty".into()}; (*first).into() }"##,
        [
            r##"assert_eq!(front(&["A","B"]),"A");"##,
            r##"assert_eq!(front(&[]),"empty"); assert_eq!(front(&[""]),"");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_challenge"##,
        r##"rb_c19e03"##,
        r##"Recognize command letters"##,
        r##"Implement fn command(c: char) -> &'static str. The exact letters `p` and `q` mean `print` and `quit`; everything else means `unknown`."##,
        r##"One arm per literal and a wildcard for every other character is enough."##,
        r##"fn command(c: char) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn command(c: char) -> &'static str { match c{'p'=>"print",'q'=>"quit",_=>"unknown"} }"##,
        [
            r##"assert_eq!(command('p'),"print"); assert_eq!(command('q'),"quit");"##,
            r##"assert_eq!(command('P'),"unknown"); assert_eq!(command('😺'),"unknown");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_shadowing_challenge"##,
        r##"rb_c19e03_shadowing"##,
        r##"Keep the original limit visible"##,
        r##"Implement fn pair_limits(default: u32, replacement: Option<u32>) -> (u32,u32). Return (original default, effective limit), using the replacement whenever present, even zero. Practice choosing a distinct name for the match binding."##,
        r##"The outer default and the matched replacement are two different values. Name both so you can use them after the match."##,
        r##"fn pair_limits(default: u32, replacement: Option<u32>) -> (u32,u32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn pair_limits(default: u32, replacement: Option<u32>) -> (u32,u32) { let effective=match replacement{Some(value)=>value,None=>default};(default,effective) }"##,
        [
            r##"assert_eq!(pair_limits(8,Some(0)),(8,0)); assert_eq!(pair_limits(8,None),(8,8));"##,
            r##"assert_eq!(pair_limits(3,Some(11)),(3,11));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_alternatives_challenge"##,
        r##"rb_c19e03_alternatives"##,
        r##"Classify queue commands"##,
        r##"Implement fn moves_row(key: char) -> bool. Return true only for `j`, `k`, `J`, or `K`."##,
        r##"An or-pattern lets four literal choices share one arm."##,
        r##"fn moves_row(key: char) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn moves_row(key: char) -> bool { matches!(key,'j'|'k'|'J'|'K') }"##,
        [
            r##"for c in ['j','k','J','K'] { assert!(moves_row(c)); }"##,
            r##"for c in ['l','1','Ｊ',' '] { assert!(!moves_row(c)); }"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_range_challenge"##,
        r##"rb_c19e03_range"##,
        r##"Find the status band"##,
        r##"Implement fn status_band(code: u16) -> &'static str. Return `ok` for 200–299 inclusive, `client` for 400–499 inclusive, and `other` otherwise."##,
        r##"Use inclusive ranges in match arms; compare each range endpoint."##,
        r##"fn status_band(code: u16) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn status_band(code: u16) -> &'static str { match code {200..=299=>"ok", 400..=499=>"client", _=>"other"} }"##,
        [
            r##"assert_eq!(status_band(200),"ok"); assert_eq!(status_band(299),"ok");"##,
            r##"assert_eq!(status_band(400),"client"); assert_eq!(status_band(499),"client");"##,
            r##"for c in [199,300,399,500] {assert_eq!(status_band(c),"other");}"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_struct_challenge"##,
        r##"rb_c19e03_struct"##,
        r##"Rename fields while unpacking"##,
        r##"Implement fn render_seat(seat: Seat) -> String. The supplied Seat has row and letter fields. Destructure it and return the row immediately followed by the letter, with no separator."##,
        r##"A struct pattern can keep the field’s name or bind the contents to a different name."##,
        r##"fn render_seat(seat: Seat) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"struct Seat {row:u8, letter:char}"##,
        r##"fn render_seat(seat: Seat) -> String { let Seat{row,letter:col}=seat; format!("{row}{col}") }"##,
        [
            r##"assert_eq!(render_seat(Seat{row:12,letter:'B'}),"12B");"##,
            r##"assert_eq!(render_seat(Seat{row:7,letter:'F'}),"7F");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_enum_challenge"##,
        r##"rb_c19e03_enum"##,
        r##"Format every dispatch result"##,
        r##"Implement fn describe(outcome: Outcome) -> String. Ready(n) becomes `ready n`, Issue(text) becomes `issue: text`, and Idle becomes `idle`. Outcome is supplied."##,
        r##"Each match arm can bind only the fields its variant has."##,
        r##"fn describe(outcome: Outcome) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"enum Outcome{Ready(u32),Issue(String),Idle}"##,
        r##"fn describe(outcome: Outcome) -> String { match outcome{Outcome::Ready(n)=>format!("ready {n}"),Outcome::Issue(s)=>format!("issue: {s}"),Outcome::Idle=>"idle".into()} }"##,
        [
            r##"assert_eq!(describe(Outcome::Ready(9)),"ready 9");"##,
            r##"assert_eq!(describe(Outcome::Issue("gate".into())),"issue: gate");"##,
            r##"assert_eq!(describe(Outcome::Idle),"idle");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_nested_enum_challenge"##,
        r##"rb_c19e03_nested_enum"##,
        r##"Extract active courier details"##,
        r##"Implement fn courier_route(job: Job) -> Option<u16>. Return the route for Job::Active(Delivery::Courier(route)). Active mail and canceled jobs both return None."##,
        r##"You can name the outer and inner variants within a single match pattern."##,
        r##"fn courier_route(job: Job) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        r##"enum Delivery{Courier(u16),Mail} enum Job{Active(Delivery),Canceled}"##,
        r##"fn courier_route(job: Job) -> Option<u16> { match job{Job::Active(Delivery::Courier(route))=>Some(route),_=>None} }"##,
        [
            r##"assert_eq!(courier_route(Job::Active(Delivery::Courier(17))),Some(17));"##,
            r##"assert_eq!(courier_route(Job::Active(Delivery::Mail)),None); assert_eq!(courier_route(Job::Canceled),None);"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_tuple_struct_challenge"##,
        r##"rb_c19e03_tuple_struct"##,
        r##"Unpack a timestamped point"##,
        r##"Implement fn snapshot(record: (u64, Point)) -> (u64,i32). Point has x and y fields; return (timestamp, x-y). Practice one nested destructuring pattern."##,
        r##"Nest the Point pattern in the second position of the tuple pattern."##,
        r##"fn snapshot(record: (u64, Point)) -> (u64,i32) {
    todo!("Replace this with your code");
}
"##,
        r##"struct Point{x:i32,y:i32}"##,
        r##"fn snapshot(record: (u64, Point)) -> (u64,i32) { let (ts, Point{x,y})=record;(ts,x-y) }"##,
        [
            r##"assert_eq!(snapshot((5,Point{x:3,y:8})),(5,-5));"##,
            r##"assert_eq!(snapshot((92,Point{x:-7,y:-8})),(92,1));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_ignore_payload_challenge"##,
        r##"rb_c19e03_ignore_payload"##,
        r##"Recognize completed work"##,
        r##"Implement fn is_done(work: Work) -> bool. Done contains the run label; check whether it is Done without using this label. Pending and Canceled are false."##,
        r##"Use `_` in the Done pattern to ignore the whole payload."##,
        r##"fn is_done(work: Work) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##"enum Work { Done(String), Pending, Canceled }"##,
        r##"fn is_done(work: Work) -> bool { matches!(work,Work::Done(_)) }"##,
        [
            r##"assert!(is_done(Work::Done("run41".into()))); assert!(is_done(Work::Done(String::new())));"##,
            r##"assert!(!is_done(Work::Pending)); assert!(!is_done(Work::Canceled));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_ignore_tuple_challenge"##,
        r##"rb_c19e03_ignore_tuple"##,
        r##"Select the route endpoints"##,
        r##"Implement fn route(item: (String, u32, String)) -> (String,String). Return the first and last labels; ignore the numeric ticket count."##,
        r##"A single `_` can stand in for the unused position."##,
        r##"fn route(item: (String, u32, String)) -> (String,String) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn route(item: (String, u32, String)) -> (String,String) { let (a,_,b)=item;(a,b) }"##,
        [
            r##"assert_eq!(route(("CAI".into(), 14, "ATH".into())),("CAI".into(),"ATH".into()));"##,
            r##"assert_eq!(route(("".into(), 0, "end".into())),("".into(),"end".into()));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_preserve_value_challenge"##,
        r##"rb_c19e03_preserve_value"##,
        r##"Inspect without taking the label"##,
        r##"Implement fn keep_label(label: Option<String>) -> (bool, Option<String>). Determine presence using a pattern that does not move the String. Return that boolean and the original Option unchanged."##,
        r##"`Some(_)` checks the variant without binding or moving its String."##,
        r##"fn keep_label(label: Option<String>) -> (bool, Option<String>) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn keep_label(label: Option<String>) -> (bool, Option<String>) { let has=matches!(label,Some(_)); (has,label) }"##,
        [
            r##"assert_eq!(keep_label(Some("route".into())),(true,Some("route".into())));"##,
            r##"assert_eq!(keep_label(None),(false,None)); assert_eq!(keep_label(Some(String::new())),(true,Some(String::new())));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_remaining_fields_challenge"##,
        r##"rb_c19e03_remaining_fields"##,
        r##"Use only the destination"##,
        r##"Implement fn destination(record: Route) -> String. Return the owned destination String from Route. Fields origin and segments do not matter; avoid listing them in the pattern."##,
        r##"Use `..` inside the struct pattern after naming the only field you need."##,
        r##"fn destination(record: Route) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"struct Route{origin:String,destination:String,segments:u32}"##,
        r##"fn destination(record: Route) -> String { let Route{destination,..}=record;destination }"##,
        [
            r##"assert_eq!(destination(Route{origin:"CAI".into(),destination:"CPH".into(),segments:2}),"CPH");"##,
            r##"assert_eq!(destination(Route{origin:"CPH".into(),destination:"CAI".into(),segments:1}),"CAI");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_remaining_tuple_challenge"##,
        r##"rb_c19e03_remaining_tuple"##,
        r##"Compare only the boundary readings"##,
        r##"Implement fn boundary(row: (i32,i32,i32,i32,i32)) -> (i32,i32). Return the first and last values, leaving the entire middle unnamed."##,
        r##"Use one `..` between the first and last pattern positions."##,
        r##"fn boundary(row: (i32,i32,i32,i32,i32)) -> (i32,i32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn boundary(row: (i32,i32,i32,i32,i32)) -> (i32,i32) { let (a,..,e)=row;(a,e) }"##,
        [
            r##"assert_eq!(boundary((3,4,1,8,-2)),(3,-2));"##,
            r##"assert_eq!(boundary((0,-100,-2,4,8)),(0,8));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_challenge"##,
        r##"rb_c19e03_guard"##,
        r##"Accept positive measurements only"##,
        r##"Implement fn usable(value: Option<i32>) -> bool. Return true only for Some(n) with n strictly greater than zero. Practice a guard on the matched number."##,
        r##"Add the extra condition after the Some pattern with `if`. The wildcard still handles None and failed guards."##,
        r##"fn usable(value: Option<i32>) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn usable(value: Option<i32>) -> bool { matches!(value,Some(n) if n>0) }"##,
        [
            r##"assert!(usable(Some(1))); assert!(usable(Some(100)));"##,
            r##"assert!(!usable(Some(0))); assert!(!usable(Some(-1))); assert!(!usable(None));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_outer_challenge"##,
        r##"rb_c19e03_guard_outer"##,
        r##"Check a selected queue"##,
        r##"Implement fn selected(request: Option<u16>, current: u16) -> bool. Return true if request contains current exactly. Use a match guard that compares a new binding to the outer value."##,
        r##"Naming the inner binding `current` would shadow the supplied `current`. Bind it as `requested` instead."##,
        r##"fn selected(request: Option<u16>, current: u16) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn selected(request: Option<u16>, current: u16) -> bool { matches!(request,Some(requested) if requested==current) }"##,
        [
            r##"assert!(selected(Some(31),31)); assert!(selected(Some(0),0));"##,
            r##"assert!(!selected(Some(32),31)); assert!(!selected(None,31));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_alternatives_challenge"##,
        r##"rb_c19e03_guard_alternatives"##,
        r##"Guard every restricted command"##,
        r##"Implement fn is_allowed(action: char, admin: bool) -> bool. Only `e` and `d` are recognized actions, and both require admin. Every other action is false."##,
        r##"Apply the same guard to the whole or-pattern rather than writing a guard on one alternative."##,
        r##"fn is_allowed(action: char, admin: bool) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn is_allowed(action: char, admin: bool) -> bool { matches!(action,'e'|'d' if admin) }"##,
        [
            r##"assert!(is_allowed('e',true)); assert!(is_allowed('d',true));"##,
            r##"assert!(!is_allowed('e',false)); assert!(!is_allowed('d',false)); assert!(!is_allowed('x',true));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_bind_range_challenge"##,
        r##"rb_c19e03_bind_range"##,
        r##"Keep the matched category number"##,
        r##"Implement fn small_category(code: u16) -> Option<u16>. Codes 10 through 19 inclusive return themselves in Some; everything else returns None. Use an at-pattern to check a range and bind the matched value together."##,
        r##"Write `name @ lower..=upper` to name only values in the accepted range."##,
        r##"fn small_category(code: u16) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn small_category(code: u16) -> Option<u16> { match code{n@10..=19=>Some(n),_=>None} }"##,
        [
            r##"assert_eq!(small_category(10),Some(10)); assert_eq!(small_category(19),Some(19));"##,
            r##"assert_eq!(small_category(9),None); assert_eq!(small_category(20),None);"##,
        ],
    ),
    practice!(
        r##"rb_c20e01_challenge"##,
        r##"rb_c20e01"##,
        r##"Make a live address explicit"##,
        r##"Implement fn counter_address(counter: &mut i32) -> *mut i32. Return a raw pointer to the same live value. Do not dereference it or perform arithmetic on the pointer."##,
        r##"Converting a mutable reference to a raw address is safe; using that address to read or write is a separate step."##,
        r##"fn counter_address(counter: &mut i32) -> *mut i32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn counter_address(counter: &mut i32) -> *mut i32 { std::ptr::from_mut(counter) }"##,
        [
            r##"let mut n=51;let addr=std::ptr::from_mut(&mut n);assert_eq!(counter_address(&mut n),addr);"##,
            r##"let (mut a,mut b)=(2,2);assert_ne!(counter_address(&mut a),counter_address(&mut b));"##,
        ],
    ),
    practice!(
        r##"rb_c20e01_split_slice_challenge"##,
        r##"rb_c20e01_split_slice"##,
        r##"Split a batch at a checked boundary"##,
        r##"Implement fn split_batch(data: &mut [i32], at: usize) -> Option<(&mut [i32], &mut [i32])>. Return two disjoint slices at a valid boundary including the endpoints. Return None for an invalid boundary. Use safe Rust."##,
        r##"Use the standard library’s checked split. The returned slices borrow the input and must not overlap."##,
        r##"fn split_batch(data: &mut [i32], at: usize) -> Option<(&mut [i32], &mut [i32])> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn split_batch(data: &mut [i32], at: usize) -> Option<(&mut [i32], &mut [i32])> { data.split_at_mut_checked(at) }"##,
        [
            r##"let mut data=[1,2,3];let (l,r)=split_batch(&mut data,1).unwrap();l[0]=7;r[1]=8;assert_eq!(data,[7,2,8]);"##,
            r##"let mut data=[3];assert!(split_batch(&mut data,2).is_none());assert!(split_batch(&mut data,0).unwrap().0.is_empty());assert!(split_batch(&mut data,1).unwrap().1.is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_challenge"##,
        r##"rb_c20e02"##,
        r##"Give an iterator one item type"##,
        r##"Implement Iterator for the provided TicketRange { next: u16, end: u16 }. Its item type is u16. Return and advance the current value while next is below end; otherwise return None."##,
        r##"Set the associated `Item` type in the impl. The upper endpoint is excluded."##,
        r##"impl Iterator for TicketRange {
    type Item = u16;
    fn next(&mut self) -> Option<Self::Item> { todo!() }
}
"##,
        r##"struct TicketRange{next:u16,end:u16}"##,
        r##"impl Iterator for TicketRange { type Item=u16; fn next(&mut self)->Option<Self::Item>{if self.next>=self.end{return None} let n=self.next;self.next+=1;Some(n)} }"##,
        [
            r##"assert_eq!(TicketRange{next:8,end:11}.collect::<Vec<_>>(),vec![8,9,10]);"##,
            r##"let mut r=TicketRange{next:5,end:2};assert_eq!(r.next(),None);assert_eq!(r.next(),None);"##,
            r##"assert_eq!(TicketRange{next:65534,end:65535}.collect::<Vec<_>>(),vec![65534]);"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_addition_challenge"##,
        r##"rb_c20e02_addition"##,
        r##"Add grid offsets"##,
        r##"Implement `std::ops::Add` for Offset(i32, i32), producing Offset with each coordinate added independently. Values fit in i32."##,
        r##"The trait’s Output is the resulting type. It owns both operands, so read the two pairs directly."##,
        r##"impl std::ops::Add for Offset {
    type Output = Offset;
    fn add(self, rhs: Offset) -> Self::Output { todo!() }
}
"##,
        r##"#[derive(Debug,PartialEq)] struct Offset(i32,i32);"##,
        r##"impl std::ops::Add for Offset { type Output=Self; fn add(self,rhs:Self)->Self {Self(self.0+rhs.0,self.1+rhs.1)} }"##,
        [
            r##"assert_eq!(Offset(2,-7)+Offset(5,9),Offset(7,2));"##,
            r##"assert_eq!(Offset(-9,0)+Offset(0,-2),Offset(-9,-2));"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_unit_addition_challenge"##,
        r##"rb_c20e02_unit_addition"##,
        r##"Add seconds to minutes"##,
        r##"Implement Add<Seconds> for Minutes with Seconds as output. Convert minutes to seconds before adding. Both supplied types are tuple structs wrapping u32; fixtures fit in u32."##,
        r##"Name a distinct right-hand type and output in the implementation."##,
        r##"impl std::ops::Add<Seconds> for Minutes {
    type Output = Seconds;
    fn add(self, rhs: Seconds) -> Seconds { todo!() }
}
"##,
        r##"struct Minutes(u32); #[derive(Debug,PartialEq)] struct Seconds(u32);"##,
        r##"impl std::ops::Add<Seconds> for Minutes { type Output=Seconds;fn add(self,rhs:Seconds)->Seconds{Seconds(self.0*60+rhs.0)} }"##,
        [
            r##"assert_eq!(Minutes(3)+Seconds(37),Seconds(217));"##,
            r##"assert_eq!(Minutes(0)+Seconds(91),Seconds(91)); assert_eq!(Minutes(7)+Seconds(0),Seconds(420));"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_method_names_challenge"##,
        r##"rb_c20e02_method_names"##,
        r##"Call two meanings of one method"##,
        r##"Implement fn versions(t: &Ticket) -> (String, String). Ticket implements Printable::name and has an inherent name method. Return (trait name, inherent name). Call both methods instead of rebuilding the strings."##,
        r##"Use `Printable::name(t)` to select the trait method. Method syntax chooses the inherent method here."##,
        r##"fn versions(t: &Ticket) -> (String,String) {
    todo!("Replace this with your code");
}
"##,
        r##"struct Ticket(u32); trait Printable{fn name(&self)->String;} impl Printable for Ticket{fn name(&self)->String{format!("print-{}",self.0)}} impl Ticket{fn name(&self)->String{format!("ticket-{}",self.0)}}"##,
        r##"fn versions(t: &Ticket) -> (String,String) { (Printable::name(t),t.name()) }"##,
        [
            r##"assert_eq!(versions(&Ticket(42)),("print-42".into(),"ticket-42".into()));"##,
            r##"assert_eq!(versions(&Ticket(9)),("print-9".into(),"ticket-9".into()));"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_associated_call_challenge"##,
        r##"rb_c20e02_associated_call"##,
        r##"Name the correct associated function"##,
        r##"Implement fn channels() -> (&'static str, &'static str). Return `Pager`’s implementation of `LogTarget::channel()` followed by its inherent `channel()`. Call the actual functions."##,
        r##"When a trait method has no receiver, use fully qualified syntax to name both the type and trait."##,
        r##"fn channels() -> (&'static str,&'static str) {
    todo!("Replace this with your code");
}
"##,
        r##"trait LogTarget{fn channel()->&'static str;} struct Pager; impl LogTarget for Pager{fn channel()->&'static str{"audit"}} impl Pager{fn channel()->&'static str{"preview"}}"##,
        r##"fn channels() -> (&'static str,&'static str) { (<Pager as LogTarget>::channel(),Pager::channel()) }"##,
        [
            r##"assert_eq!(channels(),("audit","preview"));"##,
            r##"assert_ne!(channels().0,Pager::channel()); assert_eq!(channels().0,<Pager as LogTarget>::channel());"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_supertrait_challenge"##,
        r##"rb_c20e02_supertrait"##,
        r##"Bracket a displayable item"##,
        r##"Define `trait Framed: Display` with default `framed(&self) -> String` putting square brackets around the Display rendering. Supply a blanket implementation for all Display types."##,
        r##"Declare Display as a supertrait so the method can format self. Then implement Framed for any T that satisfies Display."##,
        r##"trait Framed: std::fmt::Display {
    fn framed(&self) -> String { todo!() }
}
impl<T: std::fmt::Display> Framed for T {}
"##,
        r##""##,
        r##"trait Framed: std::fmt::Display { fn framed(&self)->String {format!("[{}]",self)} } impl<T:std::fmt::Display> Framed for T { }"##,
        [
            r##"assert_eq!(36.framed(),"[36]");"##,
            r##"assert_eq!("gate B".framed(),"[gate B]"); assert_eq!("".framed(),"[]");"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_wrapper_challenge"##,
        r##"rb_c20e02_wrapper"##,
        r##"Display a local collection wrapper"##,
        r##"Implement Display for the supplied struct Summary(Vec<String>). Print its strings joined by ` | `, with no trailing separator and no text for an empty vector."##,
        r##"The wrapper is local, so you can implement Display without changing Vec. Return the formatter result."##,
        r##"impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { todo!() }
}
"##,
        r##"struct Summary(Vec<String>);"##,
        r##"impl std::fmt::Display for Summary { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}",self.0.join(" | "))} }"##,
        [
            r##"assert_eq!(Summary(vec!["a".into(),"b".into(),"c".into()]).to_string(),"a | b | c");"##,
            r##"assert_eq!(Summary(vec![]).to_string(),""); assert_eq!(Summary(vec!["solo".into()]).to_string(),"solo");"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_challenge"##,
        r##"rb_c20e03"##,
        r##"Convert between named units"##,
        r##"Implement fn to_kilometers(miles: Miles) -> Kilometers. Use exactly 1.609 kilometers per mile. Both supplied types wrap f64. Return the distinct Kilometers type."##,
        r##"Unwrap the input’s inner value and wrap the converted value in the output unit."##,
        r##"fn to_kilometers(miles: Miles) -> Kilometers {
    todo!("Replace this with your code");
}
"##,
        r##"struct Miles(f64); struct Kilometers(f64);"##,
        r##"fn to_kilometers(miles: Miles) -> Kilometers { Kilometers(miles.0*1.609) }"##,
        [
            r##"assert!((to_kilometers(Miles(2.)).0-3.218).abs()<1e-10);"##,
            r##"assert_eq!(to_kilometers(Miles(0.)).0,0.); assert!((to_kilometers(Miles(0.5)).0-0.8045).abs()<1e-10);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_private_storage_challenge"##,
        r##"rb_c20e03_private_storage"##,
        r##"Expose a count, not the map"##,
        r##"Implement `Stock::add(&mut self, code: &str, qty: u32)` and `Stock::quantity(&self, code: &str) -> u32` for the supplied Stock newtype. Repeated additions accumulate. Missing codes report zero, case-sensitive. Totals fit in u32."##,
        r##"Use the inner map’s `entry` API for adds. Lookups can use a borrowed str instead of allocating."##,
        r##"impl Stock {
    fn add(&mut self, code: &str, qty: u32) { todo!() }
    fn quantity(&self, code: &str) -> u32 { todo!() }
}
"##,
        r##"#[derive(Default)] struct Stock(std::collections::HashMap<String,u32>);"##,
        r##"impl Stock { fn add(&mut self,code:&str,qty:u32){*self.0.entry(code.to_owned()).or_default()+=qty;} fn quantity(&self,code:&str)->u32 {self.0.get(code).copied().unwrap_or_default()} }"##,
        [
            r##"let mut x=Stock::default(); x.add("A",7); x.add("A",3); x.add("B",1); assert_eq!(x.quantity("A"),10); assert_eq!(x.quantity("B"),1);"##,
            r##"let mut x=Stock::default(); x.add("B",4); assert_eq!(x.quantity("b"),0); assert_eq!(x.quantity(""),0);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_alias_challenge"##,
        r##"rb_c20e03_alias"##,
        r##"Name a unit without changing its type"##,
        r##"Define `type Millis = u64`; implement fn wait_total(a: Millis, b: u64) -> Millis returning their sum. Inputs fit in u64."##,
        r##"A type alias is an alternative name, not a new wrapper; the types can be used interchangeably."##,
        r##"type Millis = (); // Replace this with the correct alias.

fn wait_total(a: Millis, b: u64) -> Millis {
    todo!()
}
"##,
        r##""##,
        r##"type Millis = u64; fn wait_total(a: Millis, b: u64) -> Millis { a+b }"##,
        [
            r##"let a:Millis=230_u64; let result:u64=wait_total(a,15); assert_eq!(result,245);"##,
            r##"assert_eq!(wait_total(0_u64,500),500_u64);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_thunk_challenge"##,
        r##"rb_c20e03_thunk"##,
        r##"Give a queued task a name"##,
        r##"Define `type Task = Box<dyn FnOnce() -> String>` and implement `perform(task: Task) -> String`. Invoke the queued task exactly once and return its text."##,
        r##"`FnOnce` may take ownership of captured values when called. No Clone bound is needed."##,
        r##"type Task = (); // Replace with the callable type.

fn perform(task: Task) -> String {
    todo!()
}
"##,
        r##""##,
        r##"type Task = Box<dyn FnOnce() -> String>; fn perform(task: Task) -> String { task() }"##,
        [
            r##"let s=String::from("moved"); assert_eq!(perform(Box::new(move || s)),"moved");"##,
            r##"assert_eq!(perform(Box::new(|| String::new())),"");"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_result_challenge"##,
        r##"rb_c20e03_result"##,
        r##"Name a shared error type"##,
        r##"Define `type Decode<T> = Result<T, ParseFlag>`; implement fn decode_flag(input: &str) -> Decode<bool>. Exact text `on` is true and `off` is false. Otherwise return Err(ParseFlag)."##,
        r##"Let the alias keep its success type generic while fixing the error type."##,
        r##"type Decode<T> = (); // Replace with the result alias.

fn decode_flag(input: &str) -> Decode<bool> {
    todo!()
}
"##,
        r##"#[derive(Debug,PartialEq)] struct ParseFlag;"##,
        r##"type Decode<T> = Result<T, ParseFlag>; fn decode_flag(input: &str) -> Decode<bool> { match input{"on"=>Ok(true),"off"=>Ok(false),_=>Err(ParseFlag)} }"##,
        [
            r##"assert_eq!(decode_flag("on"),Ok(true)); assert_eq!(decode_flag("off"),Ok(false));"##,
            r##"assert_eq!(decode_flag("ON"), Err(ParseFlag)); assert_eq!(decode_flag(""),Err(ParseFlag)); let other:Decode<u16>=Ok(6);assert_eq!(other,Ok(6));"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_never_challenge"##,
        r##"rb_c20e03_never"##,
        r##"Keep searching until a branch makes a value"##,
        r##"Implement fn first_even(rows: &[i32]) -> Option<i32>. Use a `loop` expression: continue on odd values and break with either the first even value or None at exhaustion."##,
        r##"An iterator can provide the next value. `continue` produces no value for this iteration, while `break` sets the loop expression’s value."##,
        r##"fn first_even(rows: &[i32]) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn first_even(rows: &[i32]) -> Option<i32> { let mut it=rows.iter(); loop {match it.next(){Some(&n) if n%2==0=>break Some(n),Some(_)=>continue,None=>break None}} }"##,
        [
            r##"assert_eq!(first_even(&[-3,7,-4,12]),Some(-4));"##,
            r##"assert_eq!(first_even(&[7,3,9]),None); assert_eq!(first_even(&[]),None); assert_eq!(first_even(&[0]),Some(0));"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_dst_challenge"##,
        r##"rb_c20e03_dst"##,
        r##"Measure text and its handle"##,
        r##"Implement fn storage_measure(text: &str) -> (usize, usize) returning the byte size of the referred-to text first and the byte size of the reference itself second. No hardcoded platform size."##,
        r##"`size_of_val` can inspect a dynamically sized value; `size_of::<&str>()` tells you the size of the handle."##,
        r##"fn storage_measure(text: &str) -> (usize,usize) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn storage_measure(text: &str) -> (usize,usize) { (std::mem::size_of_val(text),std::mem::size_of::<&str>()) }"##,
        [
            r##"assert_eq!(storage_measure("ét"),(3,std::mem::size_of::<&str>()));"##,
            r##"assert_eq!(storage_measure(""),(0,std::mem::size_of::<&str>()));"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_challenge"##,
        r##"rb_c20e04"##,
        r##"Apply the same named operation twice"##,
        r##"Implement fn twice(op: fn(i32) -> i32, n: i32) -> i32. Call op with n, then again with its output. Return the second result."##,
        r##"A `fn` pointer is a callable argument. Feed the first call’s result to the second."##,
        r##"fn twice(op: fn(i32) -> i32, n: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn twice(op: fn(i32) -> i32, n: i32) -> i32 { op(op(n)) }"##,
        [
            r##"fn step(n:i32)->i32{n+3} assert_eq!(twice(step,5),11);"##,
            r##"fn square(n:i32)->i32{n*n} assert_eq!(twice(square,2),16);"##,
            r##"assert_eq!(twice(|n| n-4,0),-8);"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_generic_callable_challenge"##,
        r##"rb_c20e04_generic_callable"##,
        r##"Accept a stateful callback"##,
        r##"Implement fn transform<F: FnMut(i32) -> i32>(values: &[i32], op: F) -> Vec<i32>. Apply op to every value exactly once in input order, returning the results."##,
        r##"FnMut supports callbacks that keep mutable captured state. You can bind op as mutable or hand it to map."##,
        r##"fn transform<F: FnMut(i32) -> i32>(values: &[i32], op: F) -> Vec<i32> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn transform<F: FnMut(i32) -> i32>(values: &[i32], op: F) -> Vec<i32> { values.iter().copied().map(op).collect() }"##,
        [
            r##"let mut count=0; assert_eq!(transform(&[4,4,-2],|x|{count+=1;x+count}),vec![5,6,1]);assert_eq!(count,3);"##,
            r##"fn double(x:i32)->i32{x*2} assert_eq!(transform(&[-4,0,2],double),vec![-8,0,4]);assert!(transform(&[], |_|panic!()).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_map_function_challenge"##,
        r##"rb_c20e04_map_function"##,
        r##"Map via a method item"##,
        r##"Implement fn normalized(text: &[&str]) -> Vec<String>. Trim each input, then convert it to String. Preserve order and empty results. Practice passing named functions or method items into map."##,
        r##"Copied str references let a mapper such as `str::trim` receive the exact type it expects."##,
        r##"fn normalized(text: &[&str]) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn normalized(text: &[&str]) -> Vec<String> { text.iter().copied().map(str::trim).map(str::to_owned).collect() }"##,
        [
            r##"assert_eq!(normalized(&[" A ","","   "," b c "]),["A","","","b c"]);"##,
            r##"assert_eq!(normalized(&["\té\n"]),["é"]); assert!(normalized(&[]).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_constructor_challenge"##,
        r##"rb_c20e04_constructor"##,
        r##"Turn readings into typed events"##,
        r##"Implement fn readings(input: &[u16]) -> Vec<Event>. Create one Event::Reading(value) per input, in the same order. Event is supplied."##,
        r##"The tuple-like enum variant itself can be the callable argument to map."##,
        r##"fn readings(input: &[u16]) -> Vec<Event> {
    todo!("Replace this with your code");
}
"##,
        r##"#[derive(Debug,PartialEq)] enum Event{Reading(u16),Closed}"##,
        r##"fn readings(input: &[u16]) -> Vec<Event> { input.iter().copied().map(Event::Reading).collect() }"##,
        [
            r##"assert_eq!(readings(&[3,12,3]),vec![Event::Reading(3),Event::Reading(12),Event::Reading(3)]);"##,
            r##"assert!(readings(&[]).is_empty()); assert_ne!(readings(&[0]),vec![Event::Closed]);"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_return_closure_challenge"##,
        r##"rb_c20e04_return_closure"##,
        r##"Return a formatter with a captured prefix"##,
        r##"Implement fn prefixer(prefix: String) -> impl Fn(&str) -> String. Move the prefix into the returned closure and prepend it to every supplied value."##,
        r##"Use move so the owned prefix lives as long as the returned closure. Formatting borrows it each time."##,
        r##"fn prefixer(prefix: String) -> impl Fn(&str) -> String {
    move |_| todo!()
}
"##,
        r##""##,
        r##"fn prefixer(prefix: String) -> impl Fn(&str) -> String { move |value| format!("{prefix}{value}") }"##,
        [
            r##"let f=prefixer("ref-".into()); assert_eq!(f("21"),"ref-21");assert_eq!(f("22"),"ref-22");"##,
            r##"let p=prefixer("".into());assert_eq!(p("gate"),"gate");"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_boxed_closures_challenge"##,
        r##"rb_c20e04_boxed_closures"##,
        r##"Store differently shaped transforms together"##,
        r##"Implement fn options(offset: i32, scale: i32) -> Vec<Box<dyn Fn(i32) -> i32>>. Return two closures, ordered add offset then multiply by scale. Each closure owns the corresponding parameter."##,
        r##"Let the annotated return type coerce each distinct closure into the same boxed trait-object type."##,
        r##"fn options(offset: i32, scale: i32) -> Vec<Box<dyn Fn(i32) -> i32>> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn options(offset: i32, scale: i32) -> Vec<Box<dyn Fn(i32) -> i32>> { vec![Box::new(move |n| n+offset),Box::new(move |n| n*scale)] }"##,
        [
            r##"let f=options(3,8);assert_eq!(f.len(),2);assert_eq!(f[0](2),5);assert_eq!(f[1](2),16);"##,
            r##"let f=options(-5,-2);assert_eq!(f[0](4),-1);assert_eq!(f[1](-3),6);"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_challenge"##,
        r##"rb_c20e05"##,
        r##"Repeat captured expressions safely"##,
        r##"Define macro `gather!` to produce a vector of its supplied comma-separated expressions in order. Accept zero expressions and an optional trailing comma. Evaluate each expression once."##,
        r##"Use an `expr` fragment and repetition; use `vec!` in the expansion instead of evaluating the input in separate steps."##,
        r##"macro_rules! gather {
    ($($item:expr),* $(,)?) => { todo!() };
}
"##,
        r##""##,
        r##"macro_rules! gather { ($($item:expr),* $(,)?) => { vec![$($item),*] }; }"##,
        [
            r##"assert_eq!(gather![2+3,7,],vec![5,7]);"##,
            r##"let x:Vec<u8>=gather![];assert!(x.is_empty());"##,
            r##"let mut calls=0;let x=gather![{calls+=1;calls},{calls+=1;calls}];assert_eq!(x,vec![1,2]);assert_eq!(calls,2);"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_arms_challenge"##,
        r##"rb_c20e05_arms"##,
        r##"Choose a macro arm by input shape"##,
        r##"Define `label!` with two forms: `label!(name)` produces a String for the name; `label!(name, count)` formats `name xcount` (for example, `Boxes x4`). Both forms receive expressions."##,
        r##"Write a one-expression arm and a two-expression arm. Expand to expressions returning String."##,
        r##"macro_rules! label {
    ($name:expr) => { todo!() };
    ($name:expr, $count:expr) => { todo!() };
}
"##,
        r##""##,
        r##"macro_rules! label { ($name:expr) => { ($name).to_string() }; ($name:expr,$count:expr) => { format!("{} x{}", $name, $count) }; }"##,
        [
            r##"assert_eq!(label!("Boxes", 2+2),"Boxes x4");"##,
            r##"assert_eq!(label!(String::from("Bag")),"Bag"); assert_eq!(label!("",0)," x0");"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_generate_impl_challenge"##,
        r##"rb_c20e05_generate_impl"##,
        r##"Generate one trait implementation per type"##,
        r##"Define macro `make_category!(Type, label)` that implements the supplied `Category` trait for Type. Its associated `fn label() -> &'static str` must return the supplied label. The macro can be used more than once."##,
        r##"Capture the type with a `ty` fragment. Expand to `impl Category for …`; a literal is enough for the label."##,
        r##"macro_rules! make_category {
    ($ty:ty, $label:literal) => {
        impl Category for $ty {
            fn label() -> &'static str { todo!() }
        }
    };
}
"##,
        r##"trait Category{fn label()->&'static str;}"##,
        r##"macro_rules! make_category { ($ty:ty,$label:literal) => {impl Category for $ty { fn label()->&'static str {$label} }}; }"##,
        [
            r##"struct Small; make_category!(Small,"small"); assert_eq!(Small::label(),"small");"##,
            r##"struct A; struct B;make_category!(A,"a");make_category!(B,"b");assert_ne!(A::label(),B::label());"##,
        ],
    ),
    practice!(
        r##"rb_c21e01_challenge"##,
        r##"rb_c21e01"##,
        r##"Route one local HTTP request"##,
        r##"Implement fn status_line(first_line: &str) -> &'static str. Recognize only `GET /health HTTP/1.1` as `HTTP/1.1 200 OK`. Other paths with GET and HTTP/1.1 return `HTTP/1.1 404 Not Found`. Missing, extra or incorrect tokens return `HTTP/1.1 400 Bad Request`. A path must start with `/`. No socket is needed."##,
        r##"Split the line into tokens, validate exactly method, path and protocol, then choose a response."##,
        r##"fn status_line(first_line: &str) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn status_line(first_line: &str) -> &'static str { let mut words=first_line.split_ascii_whitespace();match (words.next(),words.next(),words.next(),words.next()){(Some("GET"),Some(path),Some("HTTP/1.1"),None) if path.starts_with('/') => if path=="/health" {"HTTP/1.1 200 OK"} else {"HTTP/1.1 404 Not Found"},_=>"HTTP/1.1 400 Bad Request"} }"##,
        [
            r##"assert_eq!(status_line("GET /health HTTP/1.1"),"HTTP/1.1 200 OK");"##,
            r##"assert_eq!(status_line("GET /healthy HTTP/1.1"),"HTTP/1.1 404 Not Found");"##,
            r##"for line in ["","POST /health HTTP/1.1","GET path HTTP/1.1","GET / HTTP/1.0","GET / HTTP/1.1 junk"]{assert_eq!(status_line(line),"HTTP/1.1 400 Bad Request");}"##,
        ],
    ),
    practice!(
        r##"rb_c21e02_challenge"##,
        r##"rb_c21e02"##,
        r##"Start workers that run local jobs"##,
        r##"Implement fn dispatch(jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>) -> Vec<std::thread::JoinHandle<i32>>. Start one local worker thread per job, return handles in submission order, and don't join inside dispatch. This models dispatch only; it is not a production-size pool."##,
        r##"`std::thread::spawn` takes an owned callable. Move each supplied job into a worker by giving it directly to spawn."##,
        r##"fn dispatch(jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>) -> Vec<std::thread::JoinHandle<i32>> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn dispatch(jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>) -> Vec<std::thread::JoinHandle<i32>> { jobs.into_iter().map(std::thread::spawn).collect() }"##,
        [
            r##"let a=std::thread::current().id();let jobs:Vec<Box<dyn FnOnce()->i32+Send>>=vec![Box::new(move||{assert_ne!(std::thread::current().id(),a);8}),Box::new(||-3)];let outputs:Vec<_>=dispatch(jobs).into_iter().map(|h|h.join().unwrap()).collect();assert_eq!(outputs,vec![8,-3]);"##,
            r##"assert!(dispatch(Vec::new()).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c21e03_challenge"##,
        r##"rb_c21e03"##,
        r##"Close a queue before joining workers"##,
        r##"Implement fn shutdown(sender: Sender<u32>, workers: Vec<JoinHandle<usize>>) -> Result<usize, &'static str>. Drop sender first so workers can finish waiting for messages. Join every worker and return the total processed count. If any worker panicked, still join the rest, then return Err("worker panicked"). The sender is the last sending handle."##,
        r##"Dispose of the sender before joining. Accumulate the successful counts and record any panic without returning early."##,
        r##"fn shutdown(sender: std::sync::mpsc::Sender<u32>, workers: Vec<std::thread::JoinHandle<usize>>) -> Result<usize,&'static str> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn shutdown(sender: std::sync::mpsc::Sender<u32>, workers: Vec<std::thread::JoinHandle<usize>>) -> Result<usize,&'static str> { drop(sender);let mut total=0;let mut failed=false;for worker in workers{match worker.join(){Ok(n)=>total+=n,Err(_)=>failed=true}} if failed{Err("worker panicked")}else{Ok(total)} }"##,
        [
            r##"let (tx,rx)=std::sync::mpsc::channel();tx.send(4).unwrap();tx.send(8).unwrap();let h=std::thread::spawn(move||rx.into_iter().count());assert_eq!(shutdown(tx,vec![h]),Ok(2));"##,
            r##"let(tx,_)=std::sync::mpsc::channel();assert_eq!(shutdown(tx,vec![]),Ok(0));"##,
            r##"let(tx,rx)=std::sync::mpsc::channel();let (done,flag)=std::sync::mpsc::channel();let h=std::thread::spawn(move||{let n=rx.into_iter().count();done.send(()).unwrap();n});let p=std::thread::spawn(||panic!("fixture failure"));assert_eq!(shutdown(tx,vec![p,h]),Err("worker panicked"));assert_eq!(flag.try_recv(),Ok(()));"##,
        ],
    ),
];
