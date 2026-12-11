//! Authored transfer exercises for Rust Book chapters 17–21.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static LATE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        r##"rb_c17e01_challenge"##,
        r##"rb_c17e01"##,
        r##"Calculate after awaiting"##,
        "Await the provided `async fn base(n: i32) -> i32`, then subtract 3 from its result.",
        example("adjusted(8).await", "13"),
        r##"Calling an async function creates a future. What makes that future produce the number you need to adjust?"##,
        r##"async fn adjusted(n: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(f).poll(&mut cx) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("expected ready fixture"),
    }
}

thread_local! { static BASE_CALLS: std::cell::RefCell<Vec<i32>> = const { std::cell::RefCell::new(Vec::new()) }; }

async fn base(n: i32) -> i32 {
    BASE_CALLS.with_borrow_mut(|calls| calls.push(n));
    n * 2
}"##,
        r##"async fn adjusted(n: i32) -> i32 {
    base(n).await - 3
}"##,
        [
            r##"assert_eq!(finish(adjusted(8)), 13);"##,
            r##"assert_eq!(finish(adjusted(-4)), -11);
BASE_CALLS.with_borrow(|calls| assert_eq!(calls, &[-4]));"##,
            r##"assert_eq!(finish(adjusted(0)), -3);"##,
        ],
    ),
    practice!(
        r##"rb_c17e02_challenge"##,
        r##"rb_c17e02"##,
        r##"Normalize a fetched label"##,
        "Await `source`, trim any present label, and return `None` if the input is `None` or whitespace-only.",
        example(
            "Future resolving to Some(\"  gate 7 \")",
            "Some(\"gate 7\")"
        ),
        r##"Await `source` first, propagate `None`, then trim the string and convert an empty result to `None`."##,
        r##"async fn clean(
    source: impl std::future::Future<Output = Option<String>>,
) -> Option<String> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(f).poll(&mut cx) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("expected ready fixture"),
    }
}"##,
        r##"async fn clean(
    source: impl std::future::Future<Output = Option<String>>,
) -> Option<String> {
    let text = source.await?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}"##,
        [
            r##"let f = std::future::ready(Some("  gate 7 ".into()));
assert_eq!(finish(clean(f)), Some("gate 7".into()));"##,
            r##"let f = std::future::ready(Some("   \t ".into()));
assert_eq!(finish(clean(f)), None);"##,
            r##"let f = std::future::ready(None);
assert_eq!(finish(clean(f)), None);"##,
        ],
    ),
    practice!(
        r##"rb_c17e03_challenge"##,
        r##"rb_c17e03"##,
        r##"Join two independent readings"##,
        "Use the supplied `join_pair(left, right)` helper to drive both futures together and preserve `(left, right)` order.",
        example("Two futures resolving to 2 and 7", "(2, 7)"),
        r##"Await the combined future. Waiting for one input by itself can stall if its sibling has not been polled yet."##,
        r##"async fn pair(
    left: impl std::future::Future<Output = i32>,
    right: impl std::future::Future<Output = i32>,
) -> (i32, i32) {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut future = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..4 {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
    panic!("both inputs must make progress")
}

async fn join_pair<L, R>(left: L, right: R) -> (i32, i32)
where
    L: std::future::Future<Output = i32>,
    R: std::future::Future<Output = i32>,
{
    let mut l = std::pin::pin!(left);
    let mut r = std::pin::pin!(right);
    let mut lv = None;
    let mut rv = None;
    std::future::poll_fn(move |cx| {
        if lv.is_none()
            && let std::task::Poll::Ready(v) = l.as_mut().poll(cx)
        {
            lv = Some(v);
        }
        if rv.is_none()
            && let std::task::Poll::Ready(v) = r.as_mut().poll(cx)
        {
            rv = Some(v);
        }
        match (lv, rv) {
            (Some(a), Some(b)) => std::task::Poll::Ready((a, b)),
            _ => std::task::Poll::Pending,
        }
    })
    .await
}"##,
        r##"async fn pair(
    left: impl std::future::Future<Output = i32>,
    right: impl std::future::Future<Output = i32>,
) -> (i32, i32) {
    join_pair(left, right).await
}"##,
        [
            r##"assert_eq!(
    finish(pair(std::future::ready(2), std::future::ready(7))),
    (2, 7)
);"##,
            r##"let flag = std::cell::Cell::new(false);
let left = std::future::poll_fn(|_| {
    if flag.get() {
        std::task::Poll::Ready(3)
    } else {
        std::task::Poll::Pending
    }
});
let right = async {
    flag.set(true);
    9
};
assert_eq!(finish(pair(left, right)), (3, 9));"##,
            r##"let flag = std::cell::Cell::new(false);
let left = async {
    flag.set(true);
    -5
};
let right = std::future::poll_fn(|_| {
    if flag.get() {
        std::task::Poll::Ready(0)
    } else {
        std::task::Poll::Pending
    }
});
assert_eq!(finish(pair(left, right)), (-5, 0));"##,
        ],
    ),
    practice!(
        r##"rb_c17e03_channel_challenge"##,
        r##"rb_c17e03_channel"##,
        r##"Combine two producer messages"##,
        "Join both receivers with `collect_pair(left, right).await` and return the sum of present values, treating `None` as `0`.",
        example("Messages Some(9) and Some(-2)", "7"),
        r##"Destructure the `(Option<i32>, Option<i32>)` tuple returned by `collect_pair(left, right).await` and default missing sides to `0`."##,
        r##"async fn sum_messages(
    left: impl std::future::Future<Output = Option<i32>>,
    right: impl std::future::Future<Output = Option<i32>>,
) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut future = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..4 {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
    panic!("both inputs must make progress")
}

async fn collect_pair<L, R>(left: L, right: R) -> (Option<i32>, Option<i32>)
where
    L: std::future::Future<Output = Option<i32>>,
    R: std::future::Future<Output = Option<i32>>,
{
    let mut l = std::pin::pin!(left);
    let mut r = std::pin::pin!(right);
    let mut a = None;
    let mut b = None;
    std::future::poll_fn(move |cx| {
        if a.is_none()
            && let std::task::Poll::Ready(x) = l.as_mut().poll(cx)
        {
            a = Some(x);
        }
        if b.is_none()
            && let std::task::Poll::Ready(x) = r.as_mut().poll(cx)
        {
            b = Some(x);
        }
        if let (Some(lv), Some(rv)) = (a, b) {
            std::task::Poll::Ready((lv, rv))
        } else {
            std::task::Poll::Pending
        }
    })
    .await
}"##,
        r##"async fn sum_messages(
    left: impl std::future::Future<Output = Option<i32>>,
    right: impl std::future::Future<Output = Option<i32>>,
) -> i32 {
    let (a, b) = collect_pair(left, right).await;
    a.unwrap_or(0) + b.unwrap_or(0)
}"##,
        [
            r##"use std::future::ready;
assert_eq!(finish(sum_messages(ready(Some(9)), ready(Some(-2)))), 7);"##,
            r##"use std::future::ready;
assert_eq!(finish(sum_messages(ready(None), ready(Some(6)))), 6);
assert_eq!(finish(sum_messages(ready(Some(-4)), ready(None))), -4);"##,
            r##"use std::future::ready;
assert_eq!(finish(sum_messages(ready(None), ready(None))), 0);"##,
            r##"let right_started = std::cell::Cell::new(false);
let left = std::future::poll_fn(|_| {
    if right_started.get() {
        std::task::Poll::Ready(Some(-2))
    } else {
        std::task::Poll::Pending
    }
});
let right = async {
    right_started.set(true);
    Some(8)
};
assert_eq!(finish(sum_messages(left, right)), 6);
let left_started = std::cell::Cell::new(false);
let left = async {
    left_started.set(true);
    None
};
let right = std::future::poll_fn(|_| {
    if left_started.get() {
        std::task::Poll::Ready(Some(7))
    } else {
        std::task::Poll::Pending
    }
});
assert_eq!(finish(sum_messages(left, right)), 7);"##,
        ],
    ),
    practice!(
        r##"rb_c17e04_challenge"##,
        r##"rb_c17e04"##,
        r##"Yield between work chunks"##,
        "Add each element in `chunks`, awaiting the supplied `yield_step()` once between each pair of chunks and never after the final element.",
        rules["An empty slice sums to `0`."],
        example("chunk_sum(&[1, 4, 2]).await", "7 after two yields"),
        r##"Compare each element's index against `chunks.len()` so `yield_step().await` only runs when another chunk remains."##,
        r##"async fn chunk_sum(chunks: &[i32]) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"fn poll_once<F>(future: std::pin::Pin<&mut F>) -> std::task::Poll<F::Output>
where
    F: std::future::Future,
{
    future.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
}

fn delayed(value: i32) -> impl std::future::Future<Output = i32> {
    let mut waited = false;
    std::future::poll_fn(move |cx| {
        if waited {
            std::task::Poll::Ready(value)
        } else {
            waited = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    })
}

async fn yield_step() {
    let _ = delayed(0).await;
}"##,
        r##"async fn chunk_sum(chunks: &[i32]) -> i32 {
    let mut sum = 0;
    for (i, &x) in chunks.iter().enumerate() {
        sum += x;
        if i + 1 < chunks.len() {
            yield_step().await;
        }
    }
    sum
}"##,
        [
            r##"let mut f = std::pin::pin!(chunk_sum(&[1, 4, 2]));
assert!(poll_once(f.as_mut()).is_pending());
assert!(poll_once(f.as_mut()).is_pending());
assert_eq!(poll_once(f.as_mut()), std::task::Poll::Ready(7));"##,
            r##"let f = std::pin::pin!(chunk_sum(&[]));
assert_eq!(poll_once(f), std::task::Poll::Ready(0));"##,
            r##"let f = std::pin::pin!(chunk_sum(&[-4]));
assert_eq!(poll_once(f), std::task::Poll::Ready(-4));"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_challenge"##,
        r##"rb_c17e05"##,
        r##"Read the next valid reading"##,
        "Use `pull(data).await` to read items one by one, returning the first non-negative value (`>= 0`) or `None` when exhausted.",
        rules["Leave later values unread."],
        example("Queue [-3, 0, 8]", "Some(0), leaving [8]"),
        r##"Pull items in a loop and return `Some(n)` as soon as an item satisfies `n >= 0`."##,
        r##"async fn next_valid(data: &mut std::collections::VecDeque<i32>) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(f).poll(&mut cx) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("expected ready fixture"),
    }
}

async fn pull(q: &mut std::collections::VecDeque<i32>) -> Option<i32> {
    q.pop_front()
}"##,
        r##"async fn next_valid(data: &mut std::collections::VecDeque<i32>) -> Option<i32> {
    while let Some(n) = pull(data).await {
        if n >= 0 {
            return Some(n);
        }
    }
    None
}"##,
        [
            r##"let mut q = [-3, 0, 8].into();
assert_eq!(finish(next_valid(&mut q)), Some(0));
assert_eq!(q.pop_front(), Some(8));"##,
            r##"let mut q = [-3, -1].into();
assert_eq!(finish(next_valid(&mut q)), None);
assert!(q.is_empty());"##,
            r##"let mut empty = std::collections::VecDeque::new();
assert_eq!(finish(next_valid(&mut empty)), None);
let mut first_ok = [5, -2].into();
assert_eq!(finish(next_valid(&mut first_ok)), Some(5));
assert_eq!(first_ok.pop_front(), Some(-2));"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_take_challenge"##,
        r##"rb_c17e05_take"##,
        r##"Stop collecting at a limit"##,
        "Use `pull(data).await` to collect at most `limit` items, stopping early on exhaustion without pulling an extra item.",
        example("Queue [2, 4, 6], limit 2", "[2, 4], leaving [6]"),
        r##"Loop up to `limit` times and break if `pull(data).await` returns `None`; a zero limit should never pull."##,
        r##"async fn collect_at_most(
    data: &mut std::collections::VecDeque<i32>,
    limit: usize,
) -> Vec<i32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(f).poll(&mut cx) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("expected ready fixture"),
    }
}

async fn pull(q: &mut std::collections::VecDeque<i32>) -> Option<i32> {
    q.pop_front()
}"##,
        r##"async fn collect_at_most(
    data: &mut std::collections::VecDeque<i32>,
    limit: usize,
) -> Vec<i32> {
    let mut out = Vec::new();
    for _ in 0..limit {
        if let Some(n) = pull(data).await {
            out.push(n);
        } else {
            break;
        }
    }
    out
}"##,
        [
            r##"let mut q = [2, 4, 6].into();
assert_eq!(finish(collect_at_most(&mut q, 2)), vec![2, 4]);
assert_eq!(q.pop_front(), Some(6));"##,
            r##"let mut q = [8].into();
assert!(finish(collect_at_most(&mut q, 0)).is_empty());
assert_eq!(finish(collect_at_most(&mut q, 9)), vec![8]);
assert!(q.is_empty());"##,
            r##"let mut empty = std::collections::VecDeque::new();
assert!(finish(collect_at_most(&mut empty, 3)).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c17e05_filter_challenge"##,
        r##"rb_c17e05_filter"##,
        r##"Filter by an async check"##,
        "Drain `data` with `pull(data).await`, keeping each ID only when `permit(id).await` returns `true`.",
        rules["Preserve read order and duplicates."],
        example("Queue [4, 7, 2, 2, 9, 11]", "[7, 2, 2]"),
        r##"Treat `permit` as the source of truth: an ID’s eligibility is not something the caller should infer."##,
        r##"async fn allowed_ids(data: &mut std::collections::VecDeque<u32>) -> Vec<u32> {
    todo!("Replace this with your code");
}
"##,
        r##"fn finish<F: std::future::Future>(f: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(f).poll(&mut cx) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("expected ready fixture"),
    }
}

async fn pull(q: &mut std::collections::VecDeque<u32>) -> Option<u32> {
    q.pop_front()
}

thread_local! { static PERMIT_CALLS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) }; }
async fn permit(n: u32) -> bool {
    PERMIT_CALLS.with_borrow_mut(|calls| calls.push(n));
    n == 2 || n == 7
}"##,
        r##"async fn allowed_ids(data: &mut std::collections::VecDeque<u32>) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some(n) = pull(data).await {
        if permit(n).await {
            out.push(n);
        }
    }
    out
}"##,
        [
            r##"let mut q = [4, 7, 2, 2, 9, 11].into();
assert_eq!(finish(allowed_ids(&mut q)), vec![7, 2, 2]);
assert!(q.is_empty());"##,
            r##"let mut q = [0, 5, 17].into();
assert!(finish(allowed_ids(&mut q)).is_empty());
assert!(q.is_empty());
PERMIT_CALLS.with_borrow(|calls| assert_eq!(calls, &[0, 5, 17]));"##,
            r##"let mut empty = std::collections::VecDeque::new();
assert!(finish(allowed_ids(&mut empty)).is_empty());
let mut all_ok = [2, 7, 2].into();
assert_eq!(finish(allowed_ids(&mut all_ok)), vec![2, 7, 2]);"##,
        ],
    ),
    practice!(
        r##"rb_c17e06_challenge"##,
        r##"rb_c17e06"##,
        r##"Implement one poll step"##,
        "If `*remaining` is `0`, return `Poll::Ready(())` without waking.",
        rules["Otherwise decrement `*remaining`, wake via `cx`, and return `Poll::Pending`."],
        example(
            "2 ticks remaining, poll once",
            "Pending, 1 tick left and one wake"
        ),
        r##"Check whether `*remaining == 0` first; only call `cx.waker().wake_by_ref()` before returning `Pending`."##,
        r##"fn poll_tick(
    remaining: &mut u8,
    cx: &mut std::task::Context<'_>,
) -> std::task::Poll<()> {
    todo!("Replace this with your code");
}
"##,
        r##"struct Counter(std::sync::atomic::AtomicUsize);

impl std::task::Wake for Counter {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

fn counter_waker() -> (std::task::Waker, std::sync::Arc<Counter>) {
    let n = std::sync::Arc::new(Counter(0.into()));
    (std::task::Waker::from(n.clone()), n)
}"##,
        r##"fn poll_tick(
    remaining: &mut u8,
    cx: &mut std::task::Context<'_>,
) -> std::task::Poll<()> {
    if *remaining == 0 {
        std::task::Poll::Ready(())
    } else {
        *remaining -= 1;
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }
}"##,
        [
            r##"let (w, n) = counter_waker();
let mut c = std::task::Context::from_waker(&w);
let mut left = 2;
assert!(poll_tick(&mut left, &mut c).is_pending());
assert_eq!(left, 1);
assert!(poll_tick(&mut left, &mut c).is_pending());
assert_eq!(left, 0);
assert!(poll_tick(&mut left, &mut c).is_ready());
assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed), 2);"##,
            r##"let (w, n) = counter_waker();
let mut c = std::task::Context::from_waker(&w);
let mut left = 0;
assert!(poll_tick(&mut left, &mut c).is_ready());
assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed), 0);"##,
            r##"let (w, n) = counter_waker();
let mut c = std::task::Context::from_waker(&w);
let mut left = 1;
assert!(poll_tick(&mut left, &mut c).is_pending());
assert_eq!(left, 0);
assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed), 1);
assert!(poll_tick(&mut left, &mut c).is_ready());
assert_eq!(n.0.load(std::sync::atomic::Ordering::Relaxed), 1);"##,
        ],
    ),
    practice!(
        r##"rb_c17e06_pinned_collection_challenge"##,
        r##"rb_c17e06_pinned_collection"##,
        r##"Poll pinned work as a group"##,
        "Poll each task once, summing `Poll::Ready` outputs and skipping `Poll::Pending` without re-polling.",
        example("Ready(2), Pending, Ready(-6)", "-4"),
        r##"Loop over `tasks` and call `task.as_mut().poll(cx)` once per element."##,
        r##"fn ready_total(
    tasks: &mut [std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>],
    cx: &mut std::task::Context<'_>,
) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##"#[allow(clippy::type_complexity)]
fn tasks() -> Vec<std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>> {
    vec![
        Box::pin(async { 2 }),
        Box::pin(delayed(100)),
        Box::pin(std::future::ready(-6)),
    ]
}

fn delayed(value: i32) -> impl std::future::Future<Output = i32> {
    let mut waited = false;
    std::future::poll_fn(move |cx| {
        if waited {
            std::task::Poll::Ready(value)
        } else {
            waited = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    })
}"##,
        r##"fn ready_total(
    tasks: &mut [std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>],
    cx: &mut std::task::Context<'_>,
) -> i32 {
    let mut sum = 0;
    for task in tasks {
        if let std::task::Poll::Ready(x) = task.as_mut().poll(cx) {
            sum += x;
        }
    }
    sum
}"##,
        [
            r##"let mut f = tasks();
let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
assert_eq!(ready_total(&mut f, &mut cx), -4);"##,
            r##"let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
assert_eq!(ready_total(&mut [], &mut cx), 0);"##,
            r##"type Task = std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>;
let mut pending: Vec<Task> = vec![Box::pin(delayed(10)), Box::pin(delayed(25))];
let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
assert_eq!(ready_total(&mut pending, &mut cx), 0);
assert_eq!(ready_total(&mut pending, &mut cx), 35);"##,
        ],
    ),
    practice!(
        r##"rb_c18e01_challenge"##,
        r##"rb_c18e01"##,
        r##"Keep the running average in sync"##,
        "Implement `new`, `push`, `pop`, and `average` on the supplied `Readings` struct (`values: Vec<i32>`, `sum: i64`).",
        rules["Start empty, append on `push`, and have `pop` remove and return the last reading, or `None` when empty. Return `None` from `average` when empty, or the arithmetic mean otherwise.", "Keep `sum` in sync on every `push` and `pop`."],
        example("Push 2 and 5 into empty readings.", "Average of 3.5"),
        r##"A push followed by a pop should leave both fields exactly as they were before."##,
        r##"impl Readings {
    fn new() -> Self {
        todo!()
    }

    fn push(&mut self, x: i32) {
        todo!()
    }

    fn pop(&mut self) -> Option<i32> {
        todo!()
    }

    fn average(&self) -> Option<f64> {
        todo!()
    }
}
"##,
        r##"struct Readings {
    values: Vec<i32>,
    sum: i64,
}"##,
        r##"impl Readings {
    fn new() -> Self {
        Self {
            values: Vec::new(),
            sum: 0,
        }
    }

    fn push(&mut self, x: i32) {
        self.values.push(x);
        self.sum += i64::from(x);
    }

    fn pop(&mut self) -> Option<i32> {
        let x = self.values.pop()?;
        self.sum -= i64::from(x);
        Some(x)
    }

    fn average(&self) -> Option<f64> {
        if self.values.is_empty() {
            None
        } else {
            Some(self.sum as f64 / self.values.len() as f64)
        }
    }
}"##,
        [
            r##"let mut r = Readings::new();
assert_eq!(r.average(), None);
r.push(2);
r.push(5);
assert_eq!(r.average(), Some(3.5));
assert_eq!(r.pop(), Some(5));
assert_eq!(r.average(), Some(2.0));"##,
            r##"let mut r = Readings::new();
assert_eq!(r.pop(), None);
assert_eq!(r.sum, 0);
r.push(-3);
assert_eq!(r.sum, -3);
r.push(1);
assert_eq!(r.sum, -2);
assert_eq!(r.average(), Some(-1.0));
assert_eq!(r.pop(), Some(1));
assert_eq!(r.sum, -3);
assert_eq!(r.pop(), Some(-3));
assert_eq!(r.sum, 0);
assert_eq!(r.average(), None);"##,
            r##"let mut r = Readings::new();
r.push(i32::MAX);
r.push(i32::MAX);
assert_eq!(r.average(), Some(f64::from(i32::MAX)));"##,
            r##"let mut r = Readings::new();
r.push(10);
assert_eq!(r.pop(), Some(10));
assert_eq!(r.average(), None);
r.push(4);
r.push(8);
assert_eq!(r.average(), Some(6.0));"##,
        ],
    ),
    practice!(
        r##"rb_c18e01_trait_defaults_challenge"##,
        r##"rb_c18e01_trait_defaults"##,
        r##"Give summaries a useful default"##,
        "Implement `Report` with required `name(&self) -> &str` and default `summary(&self) -> String` returning `\"Report: \"` followed by `name`.",
        rules["Implement `Report` for the provided `Daily(&'static str)` and `Urgent(&'static str)`, overriding `summary` only on `Urgent` to return `\"URGENT: \"` followed by `name`."],
        example("Daily(\"roster\").summary()", "\"Report: roster\""),
        r##"Let `Daily` inherit the default method; `Report::summary` can call `self.name()` directly."##,
        r##"trait Report {
    fn name(&self) -> &str;

    fn summary(&self) -> String {
        todo!()
    }
}

impl Report for Daily {
    fn name(&self) -> &str {
        todo!()
    }
}

impl Report for Urgent {
    fn name(&self) -> &str {
        todo!()
    }

    fn summary(&self) -> String {
        todo!()
    }
}
"##,
        r##"struct Daily(&'static str);
struct Urgent(&'static str);"##,
        r##"trait Report {
    fn name(&self) -> &str;

    fn summary(&self) -> String {
        format!("Report: {}", self.name())
    }
}

impl Report for Daily {
    fn name(&self) -> &str {
        self.0
    }
}

impl Report for Urgent {
    fn name(&self) -> &str {
        self.0
    }

    fn summary(&self) -> String {
        format!("URGENT: {}", self.name())
    }
}"##,
        [
            r##"let d = Daily("roster");
assert_eq!(d.name(), "roster");
assert_eq!(d.summary(), "Report: roster");
assert_eq!(Daily("audit").summary(), "Report: audit");"##,
            r##"let u = Urgent("recall");
assert_eq!(u.name(), "recall");
assert_eq!(u.summary(), "URGENT: recall");"##,
            r##"struct Other;
impl Report for Other {
    fn name(&self) -> &str {
        "other"
    }
}
assert_eq!(Other.summary(), "Report: other");"##,
        ],
    ),
    practice!(
        r##"rb_c18e02_challenge"##,
        r##"rb_c18e02"##,
        r##"Render unlike items together"##,
        "Call the supplied `Render::render` method on each trait object.",
        rules["Return the resulting strings in input order."],
        example(
            "Number(8), Label(\"exit\"), Number(-1)",
            "[\"#8\", \"exit\", \"#-1\"]"
        ),
        r##"Iterate over the slice and call `.render()` on each boxed trait object without inspecting concrete types."##,
        r##"fn render_all(items: &[Box<dyn Render>]) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##"trait Render {
    fn render(&self) -> String;
}

struct Number(i32);
struct Label(&'static str);

impl Render for Number {
    fn render(&self) -> String {
        format!("#{}", self.0)
    }
}

impl Render for Label {
    fn render(&self) -> String {
        self.0.into()
    }
}"##,
        r##"fn render_all(items: &[Box<dyn Render>]) -> Vec<String> {
    items.iter().map(|item| item.render()).collect()
}"##,
        [
            r##"let items: Vec<Box<dyn Render>> = vec![
    Box::new(Number(8)),
    Box::new(Label("exit")),
    Box::new(Number(-1)),
];
assert_eq!(render_all(&items), ["#8", "exit", "#-1"]);"##,
            r##"assert!(render_all(&[]).is_empty());"##,
            r##"struct Other;
impl Render for Other {
    fn render(&self) -> String {
        "custom".into()
    }
}
let items: Vec<Box<dyn Render>> = vec![Box::new(Other), Box::new(Label("ok"))];
assert_eq!(render_all(&items), ["custom", "ok"]);"##,
        ],
    ),
    practice!(
        r##"rb_c18e03_challenge"##,
        r##"rb_c18e03"##,
        r##"Gate publication behind a state object"##,
        "Implement `submit` and `approve` on the supplied `Record` struct holding `state: Box<dyn ReviewState>`. `ReviewState` defines `submitted(&self) -> Box<dyn ReviewState>` and `approved(&self) -> Box<dyn ReviewState>`.",
        rules["Delegate each transition to the active state and store the returned box."],
        example("Draft → submit → approve", "Visible only after approval"),
        r##"`Record` does not need to inspect which concrete state it holds; call the transition method on `self.state` and replace `self.state`."##,
        r##"impl Record {
    fn submit(&mut self) {
        todo!()
    }

    fn approve(&mut self) {
        todo!()
    }
}
"##,
        r##"trait ReviewState {
    fn submitted(&self) -> Box<dyn ReviewState>;
    fn approved(&self) -> Box<dyn ReviewState>;
    fn visible(&self) -> bool {
        false
    }
}

struct Record {
    state: Box<dyn ReviewState>,
}

struct Draft;
struct Queued;
struct Released;

impl ReviewState for Draft {
    fn submitted(&self) -> Box<dyn ReviewState> {
        Box::new(Queued)
    }

    fn approved(&self) -> Box<dyn ReviewState> {
        Box::new(Draft)
    }
}

impl ReviewState for Queued {
    fn submitted(&self) -> Box<dyn ReviewState> {
        Box::new(Queued)
    }

    fn approved(&self) -> Box<dyn ReviewState> {
        Box::new(Released)
    }
}

impl ReviewState for Released {
    fn submitted(&self) -> Box<dyn ReviewState> {
        Box::new(Released)
    }

    fn approved(&self) -> Box<dyn ReviewState> {
        Box::new(Released)
    }

    fn visible(&self) -> bool {
        true
    }
}"##,
        r##"impl Record {
    fn submit(&mut self) {
        self.state = self.state.submitted();
    }

    fn approve(&mut self) {
        self.state = self.state.approved();
    }
}"##,
        [
            r##"let mut r = Record {
    state: Box::new(Draft),
};
r.approve();
assert!(!r.state.visible());
r.submit();
assert!(!r.state.visible());
r.approve();
assert!(r.state.visible());"##,
            r##"let mut r = Record {
    state: Box::new(Queued),
};
r.approve();
r.submit();
assert!(r.state.visible());"##,
            r##"let mut r = Record {
    state: Box::new(Draft),
};
r.submit();
r.submit();
assert!(!r.state.visible());
r.approve();
r.approve();
assert!(r.state.visible());"##,
            r##"struct CustomState(bool);
impl ReviewState for CustomState {
    fn submitted(&self) -> Box<dyn ReviewState> {
        Box::new(CustomState(self.0))
    }

    fn approved(&self) -> Box<dyn ReviewState> {
        Box::new(CustomState(true))
    }

    fn visible(&self) -> bool {
        self.0
    }
}
let mut r = Record {
    state: Box::new(CustomState(false)),
};
r.submit();
assert!(!r.state.visible());
r.approve();
assert!(r.state.visible());"##,
        ],
    ),
    practice!(
        r##"rb_c18e03_typed_states_challenge"##,
        r##"rb_c18e03_typed_states"##,
        r##"Make unreviewed text unpublishable"##,
        r##"Implement `DraftCard::submit(self) -> ReviewCard` and `ReviewCard::approve(self) -> LiveCard` for the supplied tuple structs, moving the inner `String` forward unchanged at each step."##,
        example(
            "DraftCard(\"boarding\".into()).submit().approve()",
            "Live card containing \"boarding\""
        ),
        r##"Consume `self` by value and move `self.0` into the next tuple struct constructor."##,
        r##"impl DraftCard {
    fn submit(self) -> ReviewCard {
        todo!()
    }
}

impl ReviewCard {
    fn approve(self) -> LiveCard {
        todo!()
    }
}
"##,
        r##"struct DraftCard(String);
struct ReviewCard(String);
struct LiveCard(String);"##,
        r##"impl DraftCard {
    fn submit(self) -> ReviewCard {
        ReviewCard(self.0)
    }
}

impl ReviewCard {
    fn approve(self) -> LiveCard {
        LiveCard(self.0)
    }
}"##,
        [
            r##"let live = DraftCard("boarding".into()).submit().approve();
assert_eq!(live.0, "boarding");"##,
            r##"assert_eq!(ReviewCard(String::new()).approve().0, "");"##,
            r##"let review: ReviewCard = DraftCard("gate 4 - ready".into()).submit();
assert_eq!(review.0, "gate 4 - ready");
let live: LiveCard = review.approve();
assert_eq!(live.0, "gate 4 - ready");"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_challenge"##,
        r##"rb_c19e01"##,
        r##"Unpack the dimensions"##,
        "Destructure width and height from size, then return their product.",
        rules["The product is guaranteed to fit in u32."],
        example("area((8, 5))", "40"),
        r##"A let binding with a tuple pattern can name both dimensions at once."##,
        r##"fn area(size: (u32, u32)) -> u32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn area(size: (u32, u32)) -> u32 {
    let (width, height) = size;
    width * height
}
"##,
        [
            r##"assert_eq!(area((8, 5)), 40);"##,
            r##"assert_eq!(area((0, 7)), 0);"##,
            r##"assert_eq!(area((1, 13)), 13);"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_if_let_challenge"##,
        r##"rb_c19e01_if_let"##,
        r##"Use coupon if present"##,
        "Subtract a present discount from total, flooring the result at 0.",
        rules["If no discount is present, return total unchanged."],
        example("quoted(100, Some(12))", "88"),
        r##"Use `if let` to unpack the `Some` case, and saturating subtraction so the result never underflows past zero."##,
        r##"fn quoted(total: u32, discount: Option<u32>) -> u32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn quoted(total: u32, discount: Option<u32>) -> u32 {
    if let Some(amount) = discount {
        total.saturating_sub(amount)
    } else {
        total
    }
}
"##,
        [
            r##"assert_eq!(quoted(100, Some(12)), 88);"##,
            r##"assert_eq!(quoted(8, Some(9)), 0);"##,
            r##"assert_eq!(quoted(70, None), 70);"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_for_pattern_challenge"##,
        r##"rb_c19e01_for_pattern"##,
        r##"Find every priority row"##,
        "Return the zero-based indexes whose element is true, in ascending order.",
        example("priority_rows(&[false, true, false, true])", "vec![1, 3]"),
        r##"`rows.iter().enumerate()` yields `(usize, &bool)` pairs that a tuple pattern after `for` can unpack directly."##,
        r##"fn priority_rows(rows: &[bool]) -> Vec<usize> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn priority_rows(rows: &[bool]) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, &priority) in rows.iter().enumerate() {
        if priority {
            out.push(i);
        }
    }
    out
}
"##,
        [
            r##"assert_eq!(priority_rows(&[false, true, false, true]), vec![1, 3]);"##,
            r##"assert_eq!(priority_rows(&[true, true]), vec![0, 1]);"##,
            r##"assert!(priority_rows(&[]).is_empty()); assert!(priority_rows(&[false, false]).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_while_let_challenge"##,
        r##"rb_c19e01_while_let"##,
        r##"Drain queued messages"##,
        "Receive messages in FIFO order until all senders have disconnected and the queue is empty.",
        example(
            "Send \"one\", then \"two\", then close.",
            "[\"one\", \"two\"]"
        ),
        r##"`rx.recv()` returns `Ok` for each queued message and `Err` once disconnected; loop with `while let`."##,
        r##"fn drain(rx: std::sync::mpsc::Receiver<String>) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn drain(rx: std::sync::mpsc::Receiver<String>) -> Vec<String> {
    let mut out = Vec::new();
    while let Ok(msg) = rx.recv() {
        out.push(msg);
    }
    out
}
"##,
        [
            r##"let (tx, rx) = std::sync::mpsc::channel(); tx.send("one".into()).unwrap(); tx.send("two".into()).unwrap(); drop(tx); assert_eq!(drain(rx), ["one", "two"]);"##,
            r##"let (tx, rx) = std::sync::mpsc::channel(); drop(tx); assert!(drain(rx).is_empty());"##,
            r##"let (tx, rx) = std::sync::mpsc::channel(); tx.send(String::new()).unwrap(); tx.send("last".into()).unwrap(); drop(tx); assert_eq!(drain(rx), ["", "last"]);"##,
        ],
    ),
    practice!(
        r##"rb_c19e01_parameters_challenge"##,
        r##"rb_c19e01_parameters"##,
        r##"Compute a signed offset"##,
        "Destructure both borrowed coordinate tuples in the parameter list. Return (horizontal change, vertical change) from the first point to the second. Differences fit in i32.",
        example("delta(&(2, -5), &(-3, 7))", "(-5, 12)"),
        r##"Replace each parameter name with a borrowed tuple pattern `&(..., ...)` right in the function signature."##,
        r##"fn delta(from: &(i32, i32), to: &(i32, i32)) -> (i32, i32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn delta(&(x1, y1): &(i32, i32), &(x2, y2): &(i32, i32)) -> (i32, i32) {
    (x2 - x1, y2 - y1)
}
"##,
        [
            r##"assert_eq!(delta(&(2, -5), &(-3, 7)), (-5, 12));"##,
            r##"assert_eq!(delta(&(-4, -2), &(-4, -2)), (0, 0));"##,
            r##"assert_eq!(delta(&(0, 10), &(4, -3)), (4, -13));"##,
        ],
    ),
    practice!(
        r##"rb_c19e02_challenge"##,
        r##"rb_c19e02"##,
        r##"Handle the missing first item"##,
        "Return the first label as a String, or `\"empty\"` when the slice has no items.",
        rules["Use a refutable pattern with `let ... else`."],
        example("front(&[\"A\", \"B\"])", "\"A\""),
        r##"A slice pattern with one named element and `..` fails on an empty slice, letting the `else` block return `"empty"`."##,
        r##"fn front(labels: &[&str]) -> String {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn front(labels: &[&str]) -> String {
    let [first, ..] = labels else {
        return String::from("empty");
    };
    (*first).to_string()
}
"##,
        [
            r##"assert_eq!(front(&["A", "B"]), "A");"##,
            r##"assert_eq!(front(&[]), "empty");"##,
            r##"assert_eq!(front(&[""]), "");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_challenge"##,
        r##"rb_c19e03"##,
        r##"Recognize command letters"##,
        "Return `\"print\"` for `'p'`, `\"quit\"` for `'q'`, and `\"unknown\"` for every other character.",
        example("command('p')", "\"print\""),
        r##"Match each literal character in its own arm and finish with a wildcard `_` arm."##,
        r##"fn command(c: char) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn command(c: char) -> &'static str {
    match c {
        'p' => "print",
        'q' => "quit",
        _ => "unknown",
    }
}
"##,
        [
            r##"assert_eq!(command('p'), "print"); assert_eq!(command('q'), "quit");"##,
            r##"assert_eq!(command('P'), "unknown"); assert_eq!(command('1'), "unknown");"##,
            r##"assert_eq!(command('😺'), "unknown"); assert_eq!(command(' '), "unknown");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_shadowing_challenge"##,
        r##"rb_c19e03_shadowing"##,
        r##"Keep the original limit visible"##,
        "Return (original default, effective limit), using replacement whenever it is Some, even when Some(0).",
        example("pair_limits(8, Some(0))", "(8, 0)"),
        r##"Choose a fresh binding name inside the `Some` arm so it does not shadow the outer `default` parameter."##,
        r##"fn pair_limits(default: u32, replacement: Option<u32>) -> (u32, u32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn pair_limits(default: u32, replacement: Option<u32>) -> (u32, u32) {
    let effective = match replacement {
        Some(value) => value,
        None => default,
    };
    (default, effective)
}
"##,
        [
            r##"assert_eq!(pair_limits(8, Some(0)), (8, 0));"##,
            r##"assert_eq!(pair_limits(8, None), (8, 8));"##,
            r##"assert_eq!(pair_limits(3, Some(11)), (3, 11));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_alternatives_challenge"##,
        r##"rb_c19e03_alternatives"##,
        r##"Classify queue commands"##,
        "Return true only for `'j'`, `'k'`, `'J'`, or `'K'`, and false for every other character.",
        example("moves_row('J')", "true"),
        r##"Join the four character literals with `|` in a single pattern."##,
        r##"fn moves_row(key: char) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn moves_row(key: char) -> bool {
    matches!(key, 'j' | 'k' | 'J' | 'K')
}
"##,
        [
            r##"for c in ['j', 'k', 'J', 'K'] { assert!(moves_row(c)); }"##,
            r##"for c in ['h', 'l', '1'] { assert!(!moves_row(c)); }"##,
            r##"for c in ['Ｊ', ' ', '\n'] { assert!(!moves_row(c)); }"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_range_challenge"##,
        r##"rb_c19e03_range"##,
        r##"Find the status band"##,
        "Return `\"ok\"` for 200..=299, `\"client\"` for 400..=499, and `\"other\"` for all other status codes.",
        example("status_band(200)", "\"ok\""),
        r##"Use inclusive range patterns `..=` for both numeric bands and `_` for everything outside them."##,
        r##"fn status_band(code: u16) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn status_band(code: u16) -> &'static str {
    match code {
        200..=299 => "ok",
        400..=499 => "client",
        _ => "other",
    }
}
"##,
        [
            r##"assert_eq!(status_band(200), "ok"); assert_eq!(status_band(299), "ok");"##,
            r##"assert_eq!(status_band(400), "client"); assert_eq!(status_band(499), "client");"##,
            r##"for c in [0, 199, 300, 399, 500] { assert_eq!(status_band(c), "other"); }"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_struct_challenge"##,
        r##"rb_c19e03_struct"##,
        r##"Rename fields while unpacking"##,
        "The supplied Seat struct has `row: u8` and `letter: char`.",
        rules["Destructure it and return the row immediately followed by the letter."],
        example("render_seat(Seat { row: 12, letter: 'B' })", "\"12B\""),
        r##"A struct pattern can use shorthand for one field and `field: new_name` to rename the other."##,
        r##"fn render_seat(seat: Seat) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"struct Seat {
    row: u8,
    letter: char,
}
"##,
        r##"fn render_seat(seat: Seat) -> String {
    let Seat { row, letter: col } = seat;
    format!("{row}{col}")
}
"##,
        [
            r##"assert_eq!(render_seat(Seat { row: 12, letter: 'B' }), "12B");"##,
            r##"assert_eq!(render_seat(Seat { row: 7, letter: 'F' }), "7F");"##,
            r##"assert_eq!(render_seat(Seat { row: 1, letter: 'A' }), "1A");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_enum_challenge"##,
        r##"rb_c19e03_enum"##,
        r##"Format every dispatch result"##,
        "Format `Ready(n)` as `\"ready {n}\"`, `Issue(text)` as `\"issue: {text}\"`, and `Idle` as `\"idle\"`.",
        rules["Outcome is supplied."],
        example("describe(Outcome::Ready(9))", "\"ready 9\""),
        r##"Write one `match` arm per `Outcome` variant, binding only the payload that each variant carries."##,
        r##"fn describe(outcome: Outcome) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"enum Outcome {
    Ready(u32),
    Issue(String),
    Idle,
}
"##,
        r##"fn describe(outcome: Outcome) -> String {
    match outcome {
        Outcome::Ready(n) => format!("ready {n}"),
        Outcome::Issue(text) => format!("issue: {text}"),
        Outcome::Idle => String::from("idle"),
    }
}
"##,
        [
            r##"assert_eq!(describe(Outcome::Ready(9)), "ready 9");"##,
            r##"assert_eq!(describe(Outcome::Issue("gate".into())), "issue: gate");"##,
            r##"assert_eq!(describe(Outcome::Idle), "idle");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_nested_enum_challenge"##,
        r##"rb_c19e03_nested_enum"##,
        r##"Extract active courier details"##,
        "Return Some(route) when job is Active with a Courier(route) delivery, and None for Active Mail or Canceled jobs.",
        rules["Delivery and Job are supplied."],
        example(
            "courier_route(Job::Active(Delivery::Courier(17)))",
            "Some(17)"
        ),
        r##"Nest the inner `Delivery` variant pattern directly inside the outer `Job::Active(...)` pattern."##,
        r##"fn courier_route(job: Job) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        r##"enum Delivery {
    Courier(u16),
    Mail,
}

enum Job {
    Active(Delivery),
    Canceled,
}
"##,
        r##"fn courier_route(job: Job) -> Option<u16> {
    match job {
        Job::Active(Delivery::Courier(route)) => Some(route),
        _ => None,
    }
}
"##,
        [
            r##"assert_eq!(courier_route(Job::Active(Delivery::Courier(17))), Some(17));"##,
            r##"assert_eq!(courier_route(Job::Active(Delivery::Mail)), None);"##,
            r##"assert_eq!(courier_route(Job::Canceled), None);"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_tuple_struct_challenge"##,
        r##"rb_c19e03_tuple_struct"##,
        r##"Unpack a timestamped point"##,
        "The supplied Point has `x: i32` and `y: i32`.",
        rules["Destructure record in one nested pattern and return `(timestamp, x - y)`. The difference fits in `i32`."],
        example("snapshot((5, Point { x: 3, y: 8 }))", "(5, -5)"),
        r##"Place the `Point { ... }` struct pattern directly inside the second slot of the `(ts, ...)` tuple pattern."##,
        r##"fn snapshot(record: (u64, Point)) -> (u64, i32) {
    todo!("Replace this with your code");
}
"##,
        r##"struct Point {
    x: i32,
    y: i32,
}
"##,
        r##"fn snapshot(record: (u64, Point)) -> (u64, i32) {
    let (ts, Point { x, y }) = record;
    (ts, x - y)
}
"##,
        [
            r##"assert_eq!(snapshot((5, Point { x: 3, y: 8 })), (5, -5));"##,
            r##"assert_eq!(snapshot((92, Point { x: -7, y: -8 })), (92, 1));"##,
            r##"assert_eq!(snapshot((0, Point { x: 4, y: 4 })), (0, 0));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_ignore_payload_challenge"##,
        r##"rb_c19e03_ignore_payload"##,
        r##"Recognize completed work"##,
        "Return true for Done regardless of its String label, and false for Pending or Canceled.",
        rules["Work is supplied."],
        example("is_done(Work::Done(\"run41\".into()))", "true"),
        r##"Use `_` inside the `Done` tuple variant pattern so its inner string is never bound."##,
        r##"fn is_done(work: Work) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##"enum Work {
    Done(String),
    Pending,
    Canceled,
}
"##,
        r##"fn is_done(work: Work) -> bool {
    matches!(work, Work::Done(_))
}
"##,
        [
            r##"assert!(is_done(Work::Done("run41".into())));"##,
            r##"assert!(is_done(Work::Done(String::new())));"##,
            r##"assert!(!is_done(Work::Pending)); assert!(!is_done(Work::Canceled));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_ignore_tuple_challenge"##,
        r##"rb_c19e03_ignore_tuple"##,
        r##"Select the route endpoints"##,
        "Destructure item to return the first and last strings while ignoring the middle count.",
        example(
            "route((\"CAI\".into(), 14, \"ATH\".into()))",
            "(\"CAI\".into(), \"ATH\".into())"
        ),
        r##"Place `_` in the second slot of the three-element tuple pattern."##,
        r##"fn route(item: (String, u32, String)) -> (String, String) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn route(item: (String, u32, String)) -> (String, String) {
    let (origin, _, destination) = item;
    (origin, destination)
}
"##,
        [
            r##"assert_eq!(route(("CAI".into(), 14, "ATH".into())), ("CAI".into(), "ATH".into()));"##,
            r##"assert_eq!(route(("".into(), 0, "end".into())), ("".into(), "end".into()));"##,
            r##"assert_eq!(route(("HUB".into(), 999, "HUB".into())), ("HUB".into(), "HUB".into()));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_preserve_value_challenge"##,
        r##"rb_c19e03_preserve_value"##,
        r##"Inspect without taking the label"##,
        "Check whether label is Some without moving its String, then return (is_some, label).",
        example(
            "keep_label(Some(\"route\".into()))",
            "(true, Some(\"route\".into()))"
        ),
        r##"Matching `Some(_)` inspects the variant without binding or moving the inner `String`."##,
        r##"fn keep_label(label: Option<String>) -> (bool, Option<String>) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn keep_label(label: Option<String>) -> (bool, Option<String>) {
    let has_label = matches!(label, Some(_));
    (has_label, label)
}
"##,
        [
            r##"assert_eq!(keep_label(Some("route".into())), (true, Some("route".into())));"##,
            r##"assert_eq!(keep_label(None), (false, None));"##,
            r##"assert_eq!(keep_label(Some(String::new())), (true, Some(String::new())));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_remaining_fields_challenge"##,
        r##"rb_c19e03_remaining_fields"##,
        r##"Use only the destination"##,
        "Return the owned destination String from Route while ignoring `origin` and `segments` without listing them.",
        rules["Route is supplied."],
        example(
            "destination(Route { origin: \"CAI\".into(), destination: \"CPH\".into(), segments: 2 })",
            "\"CPH\""
        ),
        r##"Name the one field you want in the struct pattern and end the brace list with `..`."##,
        r##"fn destination(record: Route) -> String {
    todo!("Replace this with your code");
}
"##,
        r##"struct Route {
    origin: String,
    destination: String,
    segments: u32,
}
"##,
        r##"fn destination(record: Route) -> String {
    let Route { destination, .. } = record;
    destination
}
"##,
        [
            r##"assert_eq!(destination(Route { origin: "CAI".into(), destination: "CPH".into(), segments: 2 }), "CPH");"##,
            r##"let text = String::from("CAI");
let original = text.as_ptr();
let got = destination(Route { origin: "CPH".into(), destination: text, segments: 1 });
assert_eq!(got, "CAI");
assert_eq!(got.as_ptr(), original);"##,
            r##"assert_eq!(destination(Route { origin: "BER".into(), destination: String::new(), segments: 0 }), "");"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_remaining_tuple_challenge"##,
        r##"rb_c19e03_remaining_tuple"##,
        r##"Compare only the boundary readings"##,
        "Return the first and last numbers while ignoring all middle values with a single rest pattern.",
        example("boundary((3, 4, 1, 8, -2))", "(3, -2)"),
        r##"Place one `..` between the first binding and the last binding inside the tuple pattern."##,
        r##"fn boundary(row: (i32, i32, i32, i32, i32)) -> (i32, i32) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn boundary(row: (i32, i32, i32, i32, i32)) -> (i32, i32) {
    let (first, .., last) = row;
    (first, last)
}
"##,
        [
            r##"assert_eq!(boundary((3, 4, 1, 8, -2)), (3, -2));"##,
            r##"assert_eq!(boundary((0, -100, -2, 4, 8)), (0, 8));"##,
            r##"assert_eq!(boundary((-5, 9, 9, 9, -5)), (-5, -5));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_challenge"##,
        r##"rb_c19e03_guard"##,
        r##"Accept positive measurements only"##,
        "Return true only when value is Some(n) with n strictly greater than 0, and false for 0, negatives, and None.",
        example("usable(Some(100))", "true"),
        r##"Attach an `if` guard after the `Some` pattern to enforce the positivity check."##,
        r##"fn usable(value: Option<i32>) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn usable(value: Option<i32>) -> bool {
    matches!(value, Some(n) if n > 0)
}
"##,
        [
            r##"assert!(usable(Some(1))); assert!(usable(Some(100)));"##,
            r##"assert!(!usable(Some(0)));"##,
            r##"assert!(!usable(Some(-1))); assert!(!usable(None));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_outer_challenge"##,
        r##"rb_c19e03_guard_outer"##,
        r##"Check a selected queue"##,
        "Return true only when request holds a value equal to current, comparing against the outer parameter via a match guard.",
        example("selected(Some(31), 31)", "true"),
        r##"Bind the `Some` payload to a new name rather than `current` so the guard can compare against the outer `current`."##,
        r##"fn selected(request: Option<u16>, current: u16) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn selected(request: Option<u16>, current: u16) -> bool {
    matches!(request, Some(requested) if requested == current)
}
"##,
        [
            r##"assert!(selected(Some(31), 31)); assert!(selected(Some(0), 0));"##,
            r##"assert!(!selected(Some(32), 31));"##,
            r##"assert!(!selected(None, 31)); assert!(!selected(None, 0));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_guard_alternatives_challenge"##,
        r##"rb_c19e03_guard_alternatives"##,
        r##"Guard every restricted command"##,
        "Return true only when action is `'e'` or `'d'` and admin is true; return false otherwise.",
        example("is_allowed('e', true)", "true"),
        r##"Combine the two character patterns with `|` and attach one `if admin` guard to the combined pattern."##,
        r##"fn is_allowed(action: char, admin: bool) -> bool {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn is_allowed(action: char, admin: bool) -> bool {
    matches!(action, 'e' | 'd' if admin)
}
"##,
        [
            r##"assert!(is_allowed('e', true)); assert!(is_allowed('d', true));"##,
            r##"assert!(!is_allowed('e', false)); assert!(!is_allowed('d', false));"##,
            r##"assert!(!is_allowed('x', true)); assert!(!is_allowed('E', true));"##,
        ],
    ),
    practice!(
        r##"rb_c19e03_bind_range_challenge"##,
        r##"rb_c19e03_bind_range"##,
        r##"Keep the matched category number"##,
        "Return Some(code) when code is in 10..=19 inclusive, and None otherwise, using an `@` binding.",
        example("small_category(10)", "Some(10)"),
        r##"Use `name @ lower..=upper` in the first `match` arm to test the range and bind the matched code at once."##,
        r##"fn small_category(code: u16) -> Option<u16> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn small_category(code: u16) -> Option<u16> {
    match code {
        n @ 10..=19 => Some(n),
        _ => None,
    }
}
"##,
        [
            r##"assert_eq!(small_category(10), Some(10)); assert_eq!(small_category(19), Some(19));"##,
            r##"assert_eq!(small_category(15), Some(15));"##,
            r##"assert_eq!(small_category(0), None); assert_eq!(small_category(9), None); assert_eq!(small_category(20), None);"##,
        ],
    ),
    practice!(
        r##"rb_c20e01_challenge"##,
        r##"rb_c20e01"##,
        r##"Make a live address explicit"##,
        "Return a raw pointer to the same live value.",
        rules["Do not dereference it or perform arithmetic on the pointer."],
        example(
            "Pass a mutable counter containing 51.",
            "A pointer to that same counter"
        ),
        r##"Converting a mutable reference to a raw address is safe; using that address to read or write is a separate step."##,
        r##"fn counter_address(counter: &mut i32) -> *mut i32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn counter_address(counter: &mut i32) -> *mut i32 {
    std::ptr::from_mut(counter)
}"##,
        [
            r##"let mut n = 51;
let addr = std::ptr::from_mut(&mut n);
assert_eq!(counter_address(&mut n), addr);"##,
            r##"let (mut a, mut b) = (2, 2);
assert_ne!(counter_address(&mut a), counter_address(&mut b));"##,
            r##"let mut n = 10;
let ptr = counter_address(&mut n);
// SAFETY: `n` stays live and unaliased while reading and writing through `ptr`.
unsafe {
    assert_eq!(*ptr, 10);
    *ptr = 99;
}
assert_eq!(n, 99);"##,
        ],
    ),
    practice!(
        r##"rb_c20e01_split_slice_challenge"##,
        r##"rb_c20e01_split_slice"##,
        r##"Split a batch at a checked boundary"##,
        "Return two disjoint slices at a valid boundary including the endpoints.",
        rules["Return `None` for an invalid boundary using safe Rust."],
        example(
            "Split [1, 2, 3] at index 1.",
            "Some(([1], [2, 3])) as mutable slices"
        ),
        r##"Use the standard library’s checked split method. The returned slices borrow the input and must not overlap."##,
        r##"fn split_batch(data: &mut [i32], at: usize) -> Option<(&mut [i32], &mut [i32])> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn split_batch(data: &mut [i32], at: usize) -> Option<(&mut [i32], &mut [i32])> {
    data.split_at_mut_checked(at)
}"##,
        [
            r##"let mut data = [1, 2, 3];
let (left, right) = split_batch(&mut data, 1).unwrap();
left[0] = 7;
right[1] = 8;
assert_eq!(data, [7, 2, 8]);"##,
            r##"let mut data = [3];
assert!(split_batch(&mut data, 0).unwrap().0.is_empty());
assert!(split_batch(&mut data, 1).unwrap().1.is_empty());"##,
            r##"let mut one = [3];
assert!(split_batch(&mut one, 2).is_none());
let mut empty: [i32; 0] = [];
assert_eq!(split_batch(&mut empty, 0), Some((&mut [][..], &mut [][..])));
assert!(split_batch(&mut empty, 1).is_none());"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_challenge"##,
        r##"rb_c20e02"##,
        r##"Give an iterator one item type"##,
        "Implement `Iterator` for the provided `TicketRange { next: u16, end: u16 }`.",
        rules["Its item type is `u16`.", "Return and advance the current value while `next` is below `end`; otherwise return `None`."],
        example(
            "TicketRange { next: 8, end: 11 }.collect::<Vec<_>>()",
            "vec![8, 9, 10]"
        ),
        r##"Set the associated `Item` type in the `impl`. The upper endpoint is excluded."##,
        r##"impl Iterator for TicketRange {
    type Item = u16;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
"##,
        r##"struct TicketRange {
    next: u16,
    end: u16,
}"##,
        r##"impl Iterator for TicketRange {
    type Item = u16;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.end {
            return None;
        }
        let n = self.next;
        self.next += 1;
        Some(n)
    }
}"##,
        [
            r##"assert_eq!(TicketRange { next: 8, end: 11 }.collect::<Vec<_>>(), vec![8, 9, 10]);"##,
            r##"let mut r = TicketRange { next: 5, end: 2 };
assert_eq!(r.next(), None);
assert_eq!(r.next(), None);"##,
            r##"assert_eq!(TicketRange { next: 65534, end: 65535 }.collect::<Vec<_>>(), vec![65534]);"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_addition_challenge"##,
        r##"rb_c20e02_addition"##,
        r##"Add grid offsets"##,
        "Implement `std::ops::Add` for `Offset(i32, i32)`, producing `Offset` with each coordinate added independently.",
        rules["Values fit in `i32`."],
        example("Offset(2, -7) + Offset(5, 9)", "Offset(7, 2)"),
        r##"The trait’s `Output` is the resulting type. It owns both operands, so read the two pairs directly."##,
        r##"impl std::ops::Add for Offset {
    type Output = Offset;

    fn add(self, rhs: Offset) -> Self::Output {
        todo!()
    }
}
"##,
        r##"#[derive(Debug, PartialEq)]
struct Offset(i32, i32);"##,
        r##"impl std::ops::Add for Offset {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}"##,
        [
            r##"assert_eq!(Offset(2, -7) + Offset(5, 9), Offset(7, 2));"##,
            r##"assert_eq!(Offset(-9, 0) + Offset(0, -2), Offset(-9, -2));"##,
            r##"assert_eq!(Offset(12, -8) + Offset(-12, 8), Offset(0, 0));"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_unit_addition_challenge"##,
        r##"rb_c20e02_unit_addition"##,
        r##"Add seconds to minutes"##,
        "Implement `Add<Seconds>` for `Minutes` with `Seconds` as output.",
        rules["Convert minutes to seconds before adding.", "Both supplied types are tuple structs wrapping `u32`; fixtures fit in `u32`."],
        example("Minutes(3) + Seconds(37)", "Seconds(217)"),
        r##"Name a distinct right-hand type and output in the implementation."##,
        r##"impl std::ops::Add<Seconds> for Minutes {
    type Output = Seconds;

    fn add(self, rhs: Seconds) -> Seconds {
        todo!()
    }
}
"##,
        r##"struct Minutes(u32);

#[derive(Debug, PartialEq)]
struct Seconds(u32);"##,
        r##"impl std::ops::Add<Seconds> for Minutes {
    type Output = Seconds;

    fn add(self, rhs: Seconds) -> Seconds {
        Seconds(self.0 * 60 + rhs.0)
    }
}"##,
        [
            r##"assert_eq!(Minutes(3) + Seconds(37), Seconds(217));"##,
            r##"assert_eq!(Minutes(0) + Seconds(91), Seconds(91));"##,
            r##"assert_eq!(Minutes(7) + Seconds(0), Seconds(420));
    assert_eq!(Minutes(0) + Seconds(0), Seconds(0));"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_method_names_challenge"##,
        r##"rb_c20e02_method_names"##,
        r##"Call two meanings of one method"##,
        "`Ticket` implements `Printable::name` and has an inherent `name` method.",
        rules["Return `(trait name, inherent name)` by calling both methods."],
        example(
            "versions(&Ticket(42))",
            "(\"print-42\".into(), \"ticket-42\".into())"
        ),
        r##"Use `Printable::name(t)` to select the trait method. Method syntax chooses the inherent method here."##,
        r##"fn versions(t: &Ticket) -> (String, String) {
    todo!("Replace this with your code");
}
"##,
        r##"struct Ticket(u32);

trait Printable {
    fn name(&self) -> String;
}

impl Printable for Ticket {
    fn name(&self) -> String {
        format!("print-{}", self.0)
    }
}

impl Ticket {
    fn name(&self) -> String {
        format!("ticket-{}", self.0)
    }
}"##,
        r##"fn versions(t: &Ticket) -> (String, String) {
    (Printable::name(t), t.name())
}"##,
        [
            r##"assert_eq!(versions(&Ticket(42)), ("print-42".into(), "ticket-42".into()));"##,
            r##"assert_eq!(versions(&Ticket(0)), ("print-0".into(), "ticket-0".into()));"##,
            r##"let ticket = Ticket(9);
let (trait_name, inherent_name) = versions(&ticket);
assert_eq!(trait_name, Printable::name(&ticket));
assert_eq!(inherent_name, ticket.name());
assert_ne!(trait_name, inherent_name);"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_associated_call_challenge"##,
        r##"rb_c20e02_associated_call"##,
        r##"Name the correct associated function"##,
        "Return `Pager`’s implementation of `LogTarget::channel()` followed by its inherent `channel()`.",
        rules["Call the actual functions."],
        example("channels()", "(\"audit\", \"preview\")"),
        r##"When a trait method has no receiver, use fully qualified syntax to name both the type and trait."##,
        r##"fn channels() -> (&'static str, &'static str) {
    todo!("Replace this with your code");
}
"##,
        r##"trait LogTarget {
    fn channel() -> &'static str;
}

struct Pager;

impl LogTarget for Pager {
    fn channel() -> &'static str {
        "audit"
    }
}

impl Pager {
    fn channel() -> &'static str {
        "preview"
    }
}"##,
        r##"fn channels() -> (&'static str, &'static str) {
    (<Pager as LogTarget>::channel(), Pager::channel())
}"##,
        [
            r##"assert_eq!(channels(), ("audit", "preview"));"##,
            r##"assert_eq!(channels().0, <Pager as LogTarget>::channel());"##,
            r##"assert_eq!(channels().1, Pager::channel());
assert_ne!(channels().0, channels().1);"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_supertrait_challenge"##,
        r##"rb_c20e02_supertrait"##,
        r##"Bracket a displayable item"##,
        "Define `trait Framed: std::fmt::Display` with a default `framed(&self) -> String` putting square brackets around the `Display` rendering.",
        rules["Supply a blanket implementation for all `Display` types."],
        example("36.framed()", "\"[36]\""),
        r##"Declare `Display` as a supertrait so the method can format `self`. Then implement `Framed` for any `T` that satisfies `Display`."##,
        r##"trait Framed: std::fmt::Display {
    fn framed(&self) -> String {
        todo!()
    }
}

impl<T: std::fmt::Display> Framed for T {}
"##,
        r##""##,
        r##"trait Framed: std::fmt::Display {
    fn framed(&self) -> String {
        format!("[{self}]")
    }
}

impl<T: std::fmt::Display> Framed for T {}"##,
        [
            r##"assert_eq!(36.framed(), "[36]");
assert_eq!((-7).framed(), "[-7]");"##,
            r##"assert_eq!("gate B".framed(), "[gate B]");
assert_eq!("".framed(), "[]");"##,
            r##"struct Tag(&'static str);
impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
assert_eq!(Tag("ok").framed(), "[ok]");"##,
        ],
    ),
    practice!(
        r##"rb_c20e02_wrapper_challenge"##,
        r##"rb_c20e02_wrapper"##,
        r##"Display a local collection wrapper"##,
        "Implement `std::fmt::Display` for the supplied `struct Summary(Vec<String>)`.",
        rules["Print its strings joined by ` | `, with no trailing separator and no text for an empty vector."],
        example("Summary containing \"a\", \"b\", \"c\"", "\"a | b | c\""),
        r##"The wrapper is local, so you can implement `Display` without changing `Vec`. Return the formatter result."##,
        r##"impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
"##,
        r##"struct Summary(Vec<String>);"##,
        r##"impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.join(" | "))
    }
}"##,
        [
            r##"assert_eq!(
    Summary(vec!["a".into(), "b".into(), "c".into()]).to_string(),
    "a | b | c"
);"##,
            r##"assert_eq!(Summary(vec!["solo".into()]).to_string(), "solo");"##,
            r##"let empty = Summary(vec![]);
assert_eq!(empty.to_string(), "");
assert_eq!(format!("<{empty}>"), "<>");"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_challenge"##,
        r##"rb_c20e03"##,
        r##"Convert between named units"##,
        "Use exactly `1.609` kilometers per mile.",
        rules["Both supplied types wrap `f64`.", "Return the distinct `Kilometers` type."],
        example("to_kilometers(Miles(2.0))", "Kilometers(3.218)"),
        r##"Unwrap the input’s inner value and wrap the converted value in the output unit."##,
        r##"fn to_kilometers(miles: Miles) -> Kilometers {
    todo!("Replace this with your code");
}
"##,
        r##"struct Miles(f64);

struct Kilometers(f64);"##,
        r##"fn to_kilometers(miles: Miles) -> Kilometers {
    Kilometers(miles.0 * 1.609)
}"##,
        [
            r##"assert!((to_kilometers(Miles(2.0)).0 - 3.218).abs() < 1e-10);"##,
            r##"assert_eq!(to_kilometers(Miles(0.0)).0, 0.0);"##,
            r##"assert!((to_kilometers(Miles(0.5)).0 - 0.8045).abs() < 1e-10);
    assert!((to_kilometers(Miles(1.0)).0 - 1.609).abs() < 1e-10);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_private_storage_challenge"##,
        r##"rb_c20e03_private_storage"##,
        r##"Expose a count, not the map"##,
        "Implement `Stock::add(&mut self, code: &str, qty: u32)` and `Stock::quantity(&self, code: &str) -> u32` for the supplied `Stock` newtype.",
        rules["Repeated additions accumulate.", "Missing codes report zero, case-sensitive.", "Totals fit in `u32`."],
        example(
            "Add 7 and then 3 to code \"A\".",
            "quantity(\"A\") returns 10"
        ),
        r##"Use the inner map’s `entry` API for adds. Lookups can use a borrowed `&str` instead of allocating."##,
        r##"impl Stock {
    fn add(&mut self, code: &str, qty: u32) {
        todo!()
    }

    fn quantity(&self, code: &str) -> u32 {
        todo!()
    }
}
"##,
        r##"#[derive(Default)]
    struct Stock(std::collections::HashMap<String, u32>);"##,
        r##"impl Stock {
    fn add(&mut self, code: &str, qty: u32) {
        *self.0.entry(code.to_owned()).or_default() += qty;
    }

    fn quantity(&self, code: &str) -> u32 {
        self.0.get(code).copied().unwrap_or_default()
    }
}"##,
        [
            r##"let mut stock = Stock::default();
stock.add("A", 7);
stock.add("A", 3);
stock.add("B", 1);
assert_eq!(stock.quantity("A"), 10);
assert_eq!(stock.quantity("B"), 1);"##,
            r##"let mut stock = Stock::default();
stock.add("B", 4);
assert_eq!(stock.quantity("b"), 0);
assert_eq!(stock.quantity(""), 0);"##,
            r##"let mut a = Stock::default();
let b = Stock::default();
a.add("X", 0);
a.add("X", 5);
assert_eq!(a.quantity("X"), 5);
assert_eq!(b.quantity("X"), 0);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_alias_challenge"##,
        r##"rb_c20e03_alias"##,
        r##"Name a unit without changing its type"##,
        "Define `type Millis = u64;` and implement `fn wait_total(a: Millis, b: u64) -> Millis` returning their sum.",
        rules["Inputs fit in `u64`."],
        example("wait_total(230, 15)", "245"),
        r##"A type alias is an alternative name, not a new wrapper; both spellings denote the same type."##,
        r##"type Millis = (); // Replace this with the correct alias.

fn wait_total(a: Millis, b: u64) -> Millis {
    todo!()
}
"##,
        r##""##,
        r##"type Millis = u64;

fn wait_total(a: Millis, b: u64) -> Millis {
    a + b
}"##,
        [
            r##"let a: Millis = 230_u64;
let result: u64 = wait_total(a, 15);
assert_eq!(result, 245);"##,
            r##"assert_eq!(wait_total(0_u64, 500), 500_u64);"##,
            r##"assert_eq!(std::any::TypeId::of::<Millis>(), std::any::TypeId::of::<u64>());
assert_eq!(wait_total(10, 20), 30);"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_thunk_challenge"##,
        r##"rb_c20e03_thunk"##,
        r##"Give a queued task a name"##,
        "Define `type Task = Box<dyn FnOnce() -> String>;` and implement `fn perform(task: Task) -> String`.",
        rules["Invoke the queued task exactly once and return its text."],
        example("A task that moves out the string \"moved\"", "\"moved\""),
        r##"`FnOnce` may take ownership of captured values when called. No `Clone` bound is needed."##,
        r##"type Task = (); // Replace with the callable type.

fn perform(task: Task) -> String {
    todo!()
}
"##,
        r##""##,
        r##"type Task = Box<dyn FnOnce() -> String>;

fn perform(task: Task) -> String {
    task()
}"##,
        [
            r##"let moved = String::from("moved");
assert_eq!(perform(Box::new(move || moved)), "moved");"##,
            r##"assert_eq!(perform(Box::new(|| String::new())), "");"##,
            r##"assert_eq!(
    std::any::TypeId::of::<Task>(),
    std::any::TypeId::of::<Box<dyn FnOnce() -> String>>()
);
let task: Task = Box::new(|| String::from("queued"));
assert_eq!(perform(task), "queued");"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_result_challenge"##,
        r##"rb_c20e03_result"##,
        r##"Name a shared error type"##,
        "Define `type Decode<T> = Result<T, ParseFlag>;` and implement `fn decode_flag(input: &str) -> Decode<bool>`.",
        rules["Exact text `\"on\"` is `true` and `\"off\"` is `false`; otherwise return `Err(ParseFlag)`."],
        example("decode_flag(\"on\")", "Ok(true)"),
        r##"Let the alias keep its success type generic while fixing the error type."##,
        r##"type Decode<T> = (); // Replace with the result alias.

fn decode_flag(input: &str) -> Decode<bool> {
    todo!()
}
"##,
        r##"#[derive(Debug, PartialEq)]
struct ParseFlag;"##,
        r##"type Decode<T> = Result<T, ParseFlag>;

fn decode_flag(input: &str) -> Decode<bool> {
    match input {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(ParseFlag),
    }
}"##,
        [
            r##"assert_eq!(decode_flag("on"), Ok(true));
assert_eq!(decode_flag("off"), Ok(false));"##,
            r##"assert_eq!(decode_flag("ON"), Err(ParseFlag));
assert_eq!(decode_flag("off "), Err(ParseFlag));
assert_eq!(decode_flag(""), Err(ParseFlag));"##,
            r##"let ok: Decode<u16> = Ok(6);
let err: Decode<&str> = Err(ParseFlag);
assert_eq!(ok, Ok(6));
assert_eq!(err, Err(ParseFlag));"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_never_challenge"##,
        r##"rb_c20e03_never"##,
        r##"Keep searching until a branch makes a value"##,
        "Use a `loop` expression: `continue` on odd values and `break` with either the first even value or `None` at exhaustion.",
        example("first_even(&[-3, 7, -4, 12])", "Some(-4)"),
        r##"An iterator can provide the next value. `continue` produces no value for this iteration, while `break` sets the loop expression’s value."##,
        r##"fn first_even(rows: &[i32]) -> Option<i32> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn first_even(rows: &[i32]) -> Option<i32> {
    let mut it = rows.iter();
    loop {
        match it.next() {
            Some(&n) if n % 2 == 0 => break Some(n),
            Some(_) => continue,
            None => break None,
        }
    }
}"##,
        [
            r##"assert_eq!(first_even(&[-3, 7, -4, 12]), Some(-4));"##,
            r##"assert_eq!(first_even(&[7, 3, 9]), None);
assert_eq!(first_even(&[]), None);"##,
            r##"assert_eq!(first_even(&[0]), Some(0));
assert_eq!(first_even(&[8, 1, 2]), Some(8));"##,
        ],
    ),
    practice!(
        r##"rb_c20e03_dst_challenge"##,
        r##"rb_c20e03_dst"##,
        r##"Measure text and its handle"##,
        "Return the byte size of the text followed by the byte size of the reference itself.",
        rules["Do not hardcode the platform pointer size."],
        example(
            "storage_measure(\"ét\")",
            "(3, std::mem::size_of::<&str>())"
        ),
        r##"`size_of_val` can inspect a dynamically sized value; `size_of::<&str>()` tells you the size of the handle."##,
        r##"fn storage_measure(text: &str) -> (usize, usize) {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn storage_measure(text: &str) -> (usize, usize) {
    (std::mem::size_of_val(text), std::mem::size_of::<&str>())
}"##,
        [
            r##"assert_eq!(storage_measure("ét"), (3, std::mem::size_of::<&str>()));"##,
            r##"assert_eq!(storage_measure(""), (0, std::mem::size_of::<&str>()));"##,
            r##"let owned = "hello".repeat(3);
assert_eq!(storage_measure(&owned), (15, std::mem::size_of::<&str>()));"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_challenge"##,
        r##"rb_c20e04"##,
        r##"Apply the same named operation twice"##,
        "Call `op` with `n`, then again with its output. Return the second result.",
        example("Apply a step that adds 3 twice, starting at 5.", "11"),
        r##"A `fn` pointer is a callable argument. Feed the first call’s result to the second."##,
        r##"fn twice(op: fn(i32) -> i32, n: i32) -> i32 {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn twice(op: fn(i32) -> i32, n: i32) -> i32 {
    op(op(n))
}"##,
        [
            r##"fn step(n: i32) -> i32 {
    n + 3
}
assert_eq!(twice(step, 5), 11);"##,
            r##"fn square(n: i32) -> i32 {
    n * n
}
assert_eq!(twice(square, 2), 16);"##,
            r##"assert_eq!(twice(|n| n - 4, 0), -8);"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_generic_callable_challenge"##,
        r##"rb_c20e04_generic_callable"##,
        r##"Accept a stateful callback"##,
        "Apply `op` to every value exactly once in input order, returning the results.",
        example(
            "[4, 4, -2], adding the call number starting at 1",
            "[5, 6, 1]"
        ),
        r##"`FnMut` supports callbacks that keep mutable captured state. You can bind `op` as mutable or hand it directly to `map`."##,
        r##"fn transform<F: FnMut(i32) -> i32>(values: &[i32], op: F) -> Vec<i32> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn transform<F: FnMut(i32) -> i32>(values: &[i32], op: F) -> Vec<i32> {
    values.iter().copied().map(op).collect()
}"##,
        [
            r##"let mut count = 0;
let got = transform(&[4, 4, -2], |x| {
    count += 1;
    x + count
});
assert_eq!(got, vec![5, 6, 1]);
assert_eq!(count, 3);"##,
            r##"fn double(x: i32) -> i32 {
    x * 2
}
assert_eq!(transform(&[-4, 0, 2], double), vec![-8, 0, 4]);"##,
            r##"assert!(transform(&[], |_| panic!("must not call on empty input")).is_empty());"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_map_function_challenge"##,
        r##"rb_c20e04_map_function"##,
        r##"Map via a method item"##,
        "Trim each input, then convert it to `String`.",
        rules["Preserve order and empty results by passing named functions or method items into `map`."],
        example(
            "normalized(&[\" A \", \"\", \"   \", \" b c \"])",
            "[\"A\", \"\", \"\", \"b c\"]"
        ),
        r##"Copied `&str` references let a mapper such as `str::trim` receive the exact type it expects."##,
        r##"fn normalized(text: &[&str]) -> Vec<String> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn normalized(text: &[&str]) -> Vec<String> {
    text.iter()
        .copied()
        .map(str::trim)
        .map(str::to_owned)
        .collect()
}"##,
        [
            r##"assert_eq!(normalized(&[" A ", "", "   ", " b c "]), ["A", "", "", "b c"]);"##,
            r##"assert_eq!(normalized(&["\té\n"]), ["é"]);"##,
            r##"assert!(normalized(&[]).is_empty());
assert_eq!(normalized(&["ok", " 42"]), ["ok", "42"]);"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_constructor_challenge"##,
        r##"rb_c20e04_constructor"##,
        r##"Turn readings into typed events"##,
        "Create one `Event::Reading(value)` per input, in the same order. `Event` is supplied.",
        example(
            "readings(&[3, 12, 3])",
            "[Reading(3), Reading(12), Reading(3)]"
        ),
        r##"The tuple-like enum variant itself can be the callable argument to `map`."##,
        r##"fn readings(input: &[u16]) -> Vec<Event> {
    todo!("Replace this with your code");
}
"##,
        r##"#[derive(Debug, PartialEq)]
enum Event {
    Reading(u16),
    Closed,
}"##,
        r##"fn readings(input: &[u16]) -> Vec<Event> {
    input.iter().copied().map(Event::Reading).collect()
}"##,
        [
            r##"assert_eq!(
    readings(&[3, 12, 3]),
    vec![Event::Reading(3), Event::Reading(12), Event::Reading(3)]
);"##,
            r##"assert!(readings(&[]).is_empty());"##,
            r##"assert_eq!(
    readings(&[0, u16::MAX]),
    vec![Event::Reading(0), Event::Reading(u16::MAX)]
);
assert_ne!(readings(&[0]), vec![Event::Closed]);"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_return_closure_challenge"##,
        r##"rb_c20e04_return_closure"##,
        r##"Return a formatter with a captured prefix"##,
        "Move `prefix` into the returned closure and prepend it to every supplied value.",
        example("Prefix \"ref-\" applied to \"21\"", "\"ref-21\""),
        r##"Use `move` so the owned prefix lives as long as the returned closure. Formatting borrows it on each call."##,
        r##"fn prefixer(prefix: String) -> impl Fn(&str) -> String {
    move |_| todo!()
}
"##,
        r##""##,
        r##"fn prefixer(prefix: String) -> impl Fn(&str) -> String {
    move |value| format!("{prefix}{value}")
}"##,
        [
            r##"let fmt = prefixer("ref-".into());
assert_eq!(fmt("21"), "ref-21");
assert_eq!(fmt("22"), "ref-22");"##,
            r##"let empty = prefixer("".into());
assert_eq!(empty("gate"), "gate");"##,
            r##"let a = prefixer("a:".into());
let b = prefixer("b:".into());
assert_eq!(a(""), "a:");
assert_eq!(b("x"), "b:x");"##,
        ],
    ),
    practice!(
        r##"rb_c20e04_boxed_closures_challenge"##,
        r##"rb_c20e04_boxed_closures"##,
        r##"Store differently shaped transforms together"##,
        "Return two closures, ordered add `offset` then multiply by `scale`.",
        rules["Each closure owns its parameter."],
        example(
            "options(3, 8), call each closure with 2",
            "5 and 16, in that order"
        ),
        r##"Let the annotated return type coerce each distinct closure into the same boxed trait-object type."##,
        r##"fn options(offset: i32, scale: i32) -> Vec<Box<dyn Fn(i32) -> i32>> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn options(offset: i32, scale: i32) -> Vec<Box<dyn Fn(i32) -> i32>> {
    vec![Box::new(move |n| n + offset), Box::new(move |n| n * scale)]
}"##,
        [
            r##"let ops = options(3, 8);
assert_eq!(ops.len(), 2);
assert_eq!(ops[0](2), 5);
assert_eq!(ops[1](2), 16);"##,
            r##"let ops = options(-5, -2);
assert_eq!(ops[0](4), -1);
assert_eq!(ops[1](-3), 6);"##,
            r##"let ops = options(0, 0);
assert_eq!(ops[0](9), 9);
assert_eq!(ops[1](9), 0);"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_challenge"##,
        r##"rb_c20e05"##,
        r##"Repeat captured expressions safely"##,
        "Define macro `gather!` to produce a vector of its supplied comma-separated expressions in order.",
        rules["Accept zero expressions and an optional trailing comma.", "Evaluate each expression once."],
        example("gather![2 + 3, 7,]", "vec![5, 7]"),
        r##"Use an `expr` fragment and repetition; use `vec!` in the expansion instead of evaluating the input in separate steps."##,
        r##"macro_rules! gather {
    ($($item:expr),* $(,)?) => {
        todo!()
    };
}
"##,
        r##""##,
        r##"macro_rules! gather {
    ($($item:expr),* $(,)?) => {
        vec![$($item),*]
    };
}"##,
        [
            r##"assert_eq!(gather![2 + 3, 7,], vec![5, 7]);"##,
            r##"let empty: Vec<u8> = gather![];
    assert!(empty.is_empty());"##,
            r##"let mut calls = 0;
let out = gather![
    {
        calls += 1;
        calls
    },
    {
        calls += 1;
        calls
    }
];
assert_eq!(out, vec![1, 2]);
assert_eq!(calls, 2);"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_arms_challenge"##,
        r##"rb_c20e05_arms"##,
        r##"Choose a macro arm by input shape"##,
        "Define `label!` with two forms: `label!(name)` produces a `String` for the name; `label!(name, count)` formats `<name> x<count>` (for example, `Boxes x4`).",
        rules["Both forms receive expressions."],
        example("label!(\"Boxes\", 2 + 2)", "\"Boxes x4\""),
        r##"Write a one-expression arm and a two-expression arm. Expand to expressions returning `String`."##,
        r##"macro_rules! label {
    ($name:expr) => {
        todo!()
    };
    ($name:expr, $count:expr) => {
        todo!()
    };
}
"##,
        r##""##,
        r##"macro_rules! label {
    ($name:expr) => {
        ($name).to_string()
    };
    ($name:expr, $count:expr) => {
        format!("{} x{}", $name, $count)
    };
}"##,
        [
            r##"assert_eq!(label!("Boxes", 2 + 2), "Boxes x4");"##,
            r##"assert_eq!(label!(String::from("Bag")), "Bag");"##,
            r##"assert_eq!(label!("", 0), " x0");
assert_eq!(label!("Item"), "Item");"##,
        ],
    ),
    practice!(
        r##"rb_c20e05_generate_impl_challenge"##,
        r##"rb_c20e05_generate_impl"##,
        r##"Generate one trait implementation per type"##,
        "Define macro `make_category!(Type, label)` that implements the supplied `Category` trait for `Type`.",
        rules["Its associated `fn label() -> &'static str` must return the supplied label, and the macro can be invoked more than once."],
        example(
            "make_category!(Small, \"small\")",
            "Small::label() returns \"small\""
        ),
        r##"Capture the type with a `ty` fragment. Expand to `impl Category for …`; a `literal` fragment works for the label."##,
        r##"macro_rules! make_category {
    ($ty:ty, $label:literal) => {
        impl Category for $ty {
            fn label() -> &'static str {
                todo!()
            }
        }
    };
}
"##,
        r##"trait Category {
    fn label() -> &'static str;
}"##,
        r##"macro_rules! make_category {
    ($ty:ty, $label:literal) => {
        impl Category for $ty {
            fn label() -> &'static str {
                $label
            }
        }
    };
}"##,
        [
            r##"struct Small;
make_category!(Small, "small");
assert_eq!(Small::label(), "small");"##,
            r##"struct A;
struct B;
make_category!(A, "a");
make_category!(B, "b");
assert_ne!(A::label(), B::label());"##,
            r##"struct Boxed<T>(T);
make_category!(Boxed<u8>, "boxed-u8");
assert_eq!(Boxed::<u8>::label(), "boxed-u8");"##,
        ],
    ),
    practice!(
        r##"rb_c21e01_challenge"##,
        r##"rb_c21e01"##,
        r##"Route one local HTTP request"##,
        "Split one request line into tokens separated by ASCII whitespace. Return `HTTP/1.1 200 OK` only for the tokens `GET`, `/health`, and `HTTP/1.1`.",
        rules["Other paths with GET and HTTP/1.1 return `HTTP/1.1 404 Not Found`.", "Missing, extra, or invalid tokens return `HTTP/1.1 400 Bad Request`.", "A valid path must start with `/`.", "No socket is needed."],
        example(
            "status_line(\"GET /health HTTP/1.1\")",
            "\"HTTP/1.1 200 OK\""
        ),
        r##"Split the request line on ASCII whitespace and match on the exact three-token shape: method, path, and protocol."##,
        r##"fn status_line(first_line: &str) -> &'static str {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn status_line(first_line: &str) -> &'static str {
    let mut words = first_line.split_ascii_whitespace();
    match (words.next(), words.next(), words.next(), words.next()) {
        (Some("GET"), Some(path), Some("HTTP/1.1"), None) if path.starts_with('/') => {
            if path == "/health" {
                "HTTP/1.1 200 OK"
            } else {
                "HTTP/1.1 404 Not Found"
            }
        }
        _ => "HTTP/1.1 400 Bad Request",
    }
}
"##,
        [
            r##"assert_eq!(status_line("GET /health HTTP/1.1"), "HTTP/1.1 200 OK");"##,
            r##"assert_eq!(status_line("GET /healthy HTTP/1.1"), "HTTP/1.1 404 Not Found");"##,
            r##"assert_eq!(status_line("GET / HTTP/1.1"), "HTTP/1.1 404 Not Found");
    assert_eq!(status_line("  GET\t/health   HTTP/1.1 "), "HTTP/1.1 200 OK");"##,
            r##"for line in [
    "",
    "POST /health HTTP/1.1",
    "GET path HTTP/1.1",
    "GET / HTTP/1.0",
    "GET /health HTTP/1.1 junk",
] {
    assert_eq!(status_line(line), "HTTP/1.1 400 Bad Request");
}"##,
        ],
    ),
    practice!(
        r##"rb_c21e02_challenge"##,
        r##"rb_c21e02"##,
        r##"Start workers that run local jobs"##,
        "Start one worker thread per job, return the handles in submission order, and do not join inside dispatch.",
        example(
            "Two jobs returning 8 and -3",
            "Joining in order yields 8, then -3. The first job can confirm it ran off the caller thread."
        ),
        r##"Each boxed closure already implements `Send + 'static`, so you can move each job straight into a spawned thread and collect the handles."##,
        r##"fn dispatch(
    jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>,
) -> Vec<std::thread::JoinHandle<i32>> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn dispatch(
    jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>,
) -> Vec<std::thread::JoinHandle<i32>> {
    jobs.into_iter().map(std::thread::spawn).collect()
}
"##,
        [
            r##"let caller = std::thread::current().id();
let jobs: Vec<Box<dyn FnOnce() -> i32 + Send>> = vec![
    Box::new(move || {
        assert_ne!(std::thread::current().id(), caller);
        8
    }),
    Box::new(|| -3),
];
let outputs: Vec<_> = dispatch(jobs)
    .into_iter()
    .map(|h| h.join().unwrap())
    .collect();
assert_eq!(outputs, vec![8, -3]);"##,
            r##"assert!(dispatch(Vec::new()).is_empty());"##,
            r##"let (tx, rx) = std::sync::mpsc::channel();
let jobs: Vec<Box<dyn FnOnce() -> i32 + Send>> =
    vec![Box::new(move || rx.recv().unwrap() + 1)];
let handles = dispatch(jobs);
tx.send(41).unwrap();
let outputs: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
assert_eq!(outputs, vec![42]);"##,
            r##"let (release_first, wait_first) = std::sync::mpsc::channel();
let (release_second, wait_second) = std::sync::mpsc::channel();
let (started, ids) = std::sync::mpsc::channel();
let started2 = started.clone();
let jobs: Vec<Box<dyn FnOnce() -> i32 + Send>> = vec![
    Box::new(move || {
        started.send(std::thread::current().id()).unwrap();
        wait_first.recv().unwrap();
        10
    }),
    Box::new(move || {
        started2.send(std::thread::current().id()).unwrap();
        wait_second.recv().unwrap();
        20
    }),
];
let mut handles = dispatch(jobs).into_iter();
let first = handles.next().unwrap();
let second = handles.next().unwrap();
assert!(handles.next().is_none());
assert_ne!(ids.recv().unwrap(), ids.recv().unwrap());
release_second.send(()).unwrap();
assert_eq!(second.join().unwrap(), 20);
release_first.send(()).unwrap();
assert_eq!(first.join().unwrap(), 10);"##,
        ],
    ),
    practice!(
        r##"rb_c21e03_challenge"##,
        r##"rb_c21e03"##,
        r##"Close a queue before joining workers"##,
        "Drop sender first so workers exit their receive loops, then join every worker and return the total processed count.",
        rules["If any worker panicked, still join the remaining workers before returning Err(\"worker panicked\")."],
        example(
            "One worker drains two queued items after the sender closes.",
            "Ok(2)"
        ),
        r##"Drop the sender before looping over the workers. Accumulate counts from `Ok` results and track whether any join returned `Err` without returning early."##,
        r##"fn shutdown(
    sender: std::sync::mpsc::Sender<u32>,
    workers: Vec<std::thread::JoinHandle<usize>>,
) -> Result<usize, &'static str> {
    todo!("Replace this with your code");
}
"##,
        r##""##,
        r##"fn shutdown(
    sender: std::sync::mpsc::Sender<u32>,
    workers: Vec<std::thread::JoinHandle<usize>>,
) -> Result<usize, &'static str> {
    drop(sender);
    let mut total = 0;
    let mut failed = false;
    for worker in workers {
        match worker.join() {
            Ok(n) => total += n,
            Err(_) => failed = true,
        }
    }
    if failed {
        Err("worker panicked")
    } else {
        Ok(total)
    }
}
"##,
        [
            r##"let (tx, rx) = std::sync::mpsc::channel();
tx.send(4).unwrap();
tx.send(8).unwrap();
let h = std::thread::spawn(move || rx.into_iter().count());
assert_eq!(shutdown(tx, vec![h]), Ok(2));"##,
            r##"let (tx, _rx) = std::sync::mpsc::channel();
assert_eq!(shutdown(tx, vec![]), Ok(0));"##,
            r##"let (tx, rx) = std::sync::mpsc::channel();
let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
for v in [10, 20, 30] {
    tx.send(v).unwrap();
}
let workers: Vec<_> = (0..2)
    .map(|_| {
        let rx = std::sync::Arc::clone(&rx);
        std::thread::spawn(move || {
            let mut count = 0;
            while rx.lock().unwrap().recv().is_ok() {
                count += 1;
            }
            count
        })
    })
    .collect();
assert_eq!(shutdown(tx, workers), Ok(3));"##,
            r##"let (tx, rx) = std::sync::mpsc::channel();
let (done, flag) = std::sync::mpsc::channel();
let h = std::thread::spawn(move || {
    let n = rx.into_iter().count();
    done.send(()).unwrap();
    n
});
let p = std::thread::spawn(|| panic!("fixture failure"));
assert_eq!(shutdown(tx, vec![p, h]), Err("worker panicked"));
assert_eq!(flag.try_recv(), Ok(()));"##,
        ],
    ),
];
