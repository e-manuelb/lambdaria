//! The workshop runner (M4.5 Task 14, ADR 043): runs a player's Python
//! code and the exercise's visible tests in a Web Worker
//! (`workshop/python-worker.js`, copied to `/workshop/python-worker.js`),
//! stopped after `RUN_TIMEOUT`.
//!
//! The page never evaluates player code: it only posts the code to the
//! worker as text. Nothing about a run is sent to the server.
//!
//! One worker is kept between runs, so Pyodide loads once. A run that
//! times out (or fails in the worker) terminates its worker, and the next
//! run starts a new one; Pyodide's files then come from the browser cache.

pub mod indent;
pub mod outcome;
pub mod panel;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::workshop::RunOutcome;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::js_sys::{Function, Promise};
use web_sys::{ErrorEvent, Event, MessageEvent, Window, Worker, WorkerOptions, WorkerType};

use outcome::{WorkerNews, parse_news, parse_outcome};
use panel::stall_limit;

/// How long a run may take before its worker is terminated.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(5);

/// Where Trunk copies the worker script (`index.html`). `_headers` gives
/// this path the strict policy of ADR 043.
const WORKER_URL: &str = "/workshop/python-worker.js";

thread_local! {
    // The worker kept between runs, once it has loaded Pyodide. A run
    // takes it out and puts it back only if the run ended normally.
    // Book ch. 15 (RefCell): a `thread_local!` is shared, so the value is
    // changed through `RefCell`'s checked borrow instead of `&mut`.
    static IDLE_WORKER: RefCell<Option<Worker>> = const { RefCell::new(None) };
}

/// The runtime could not be downloaded or started; the text is for the
/// console, not for the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFailed(pub String);

/// Whether a loaded worker is waiting, so a run needs no download.
pub fn is_ready() -> bool {
    IDLE_WORKER.with(|slot| slot.borrow().is_some())
}

/// Downloads and starts the runtime, unless a worker already has it.
/// `on_progress` gets the bytes received so far.
pub async fn prepare(on_progress: impl Fn(u64)) -> Result<(), LoadFailed> {
    ready_worker(on_progress).await.map(put_back)
}

/// Runs `code`, then `tests`, and answers how it went. Never panics: a
/// failure of the run itself (a bad message, a worker that broke) is a
/// `RunOutcome::Error`; a runtime that does not load is a `LoadFailed`.
pub async fn run_python(code: &str, tests: &str) -> Result<RunOutcome, LoadFailed> {
    let worker = ready_worker(|_| {}).await?;
    let job = serde_json::json!({ "code": code, "tests": tests }).to_string();
    if let Err(message) = worker.post(&job) {
        return Ok(RunOutcome::Error { message });
    }
    // Book ch. 6 (match): one arm per way the wait can end; the compiler
    // checks that none is forgotten.
    let outcome = match worker.next_message(RUN_TIMEOUT).await {
        Answer::Message(text) => {
            let outcome = parse_outcome(&text);
            if !matches!(outcome, RunOutcome::Error { .. }) {
                // A healthy worker: keep it for the next run. After an
                // error it is dropped (terminated) instead, so a worker the
                // code may have broken never takes another job.
                put_back(worker);
            }
            outcome
        }
        Answer::Failed(message) => RunOutcome::Error { message },
        // `worker` is dropped here, which terminates it (see `Running`).
        Answer::TimedOut => RunOutcome::Timeout,
    };
    Ok(outcome)
}

/// Keeps a healthy worker for the next run.
fn put_back(worker: Running) {
    let worker = worker.keep();
    // Two runs at once each had a worker, and only one is kept. Dropping a
    // JS handle does not stop its worker, so the one replaced here is
    // terminated.
    let replaced = IDLE_WORKER.with(|slot| slot.replace(Some(worker)));
    if let Some(replaced) = replaced {
        replaced.terminate();
    }
}

/// The kept worker, or a new one once it has loaded Pyodide. The wait has
/// no fixed total, since a slow connection may need minutes; it gives up
/// when nothing moves for `stall_limit`.
async fn ready_worker(on_progress: impl Fn(u64)) -> Result<Running, LoadFailed> {
    // Book ch. 6 (Option): `take` moves the worker out and leaves `None`,
    // so two runs at once never share a worker.
    if let Some(worker) = IDLE_WORKER.with(|slot| slot.borrow_mut().take()) {
        return Ok(Running(Some(worker)));
    }
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    let worker = Worker::new_with_options(WORKER_URL, &options)
        .map_err(|e| LoadFailed(format!("worker did not start: {e:?}")))?;
    let worker = Running(Some(worker));
    let mut loaded = 0;
    // Between two waits nobody listens, but no message is lost: this
    // function goes on in a microtask, before the browser delivers the
    // worker's next message.
    loop {
        match worker.next_message(stall_limit(loaded)).await {
            Answer::Message(text) => match parse_news(&text) {
                WorkerNews::Ready => return Ok(worker),
                WorkerNews::Loaded(bytes) => {
                    loaded = bytes;
                    on_progress(bytes);
                }
                WorkerNews::LoadFailed(why) => return Err(LoadFailed(why)),
            },
            Answer::Failed(why) => return Err(LoadFailed(why)),
            Answer::TimedOut => {
                return Err(LoadFailed(format!("stalled after {loaded} bytes")));
            }
        }
    }
}

/// How a wait for the worker's next message ended.
enum Answer {
    /// The worker posted this string.
    Message(String),
    /// The worker's script failed (it could not be loaded, or it threw).
    Failed(String),
    /// Nothing came within the limit.
    TimedOut,
}

/// A worker in use. Dropping it terminates the worker, unless `keep` took
/// it out first: a timed-out run, a failed one, or a run whose future was
/// dropped halfway (the player left the screen) never leaves a worker
/// running in the background.
// Book ch. 15 (Drop): `drop` runs when the value goes out of scope, on
// every path out of `run_python`, so no early `return` can forget it.
struct Running(Option<Worker>);

impl Running {
    /// Takes the worker out, so dropping `self` leaves it running.
    fn keep(mut self) -> Worker {
        self.0
            .take()
            .expect("a Running holds its worker until kept")
    }

    fn worker(&self) -> &Worker {
        self.0
            .as_ref()
            .expect("a Running holds its worker until kept")
    }

    fn post(&self, job: &str) -> Result<(), String> {
        self.worker()
            .post_message(&job.into())
            .map_err(|e| format!("worker refused the job: {e:?}"))
    }

    /// Waits for the worker's next message, its error, or `limit`,
    /// whichever comes first.
    async fn next_message(&self, limit: Duration) -> Answer {
        let Some(window) = web_sys::window() else {
            return Answer::Failed("no window".into());
        };
        // Book ch. 17 (futures from JS promises): a JS `Promise` settles
        // when its `resolve` function is called; `JsFuture` turns it into
        // a Rust `Future` we can `.await`. The promise's executor runs
        // right away, inside `Promise::new`, so `resolve` is set when it
        // returns.
        let mut resolve = None;
        let promise = Promise::new(&mut |res, _rej| resolve = Some(res));
        let Some(resolve) = resolve else {
            return Answer::Failed("promise executor did not run".into());
        };

        // Book ch. 15 (Rc): the answer slot and `resolve` are shared by
        // three callbacks (message, error, timer) and by this function,
        // which reads the answer after the await. `Rc` counts the owners;
        // `RefCell` lets whichever callback comes first write the answer.
        let answer: Rc<RefCell<Option<Answer>>> = Rc::new(RefCell::new(None));
        let settle = {
            let answer = Rc::clone(&answer);
            Rc::new(move |a: Answer| settle_once(&answer, &resolve, a))
        };

        // Book ch. 15 (closures kept alive for JS callbacks): JS holds only
        // a pointer to each `Closure`, so the Rust side must own them for
        // as long as JS may call them. `Listeners` owns all three and, when
        // dropped at the end of this function (or if the future is
        // dropped), detaches them first, so JS never calls a freed
        // closure. Nothing is `forget`-ed, so nothing leaks per run.
        let on_message = {
            let settle = Rc::clone(&settle);
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                // A non-string message is garbage; `parse_outcome` turns
                // it into an error.
                settle(Answer::Message(
                    event.data().as_string().unwrap_or_default(),
                ));
            })
        };
        let on_error = {
            let settle = Rc::clone(&settle);
            Closure::<dyn FnMut(Event)>::new(move |event: Event| {
                // The worker's own error stays in the worker.
                event.prevent_default();
                // A script that threw sends an `ErrorEvent`, with a message.
                // One that could not be loaded (a 404) sends a plain
                // `Event`, without one. `dyn_ref` checks the JS type and
                // answers `None` for the plain one (Book ch. 6, Option).
                let message = event.dyn_ref::<ErrorEvent>().map_or_else(
                    || "worker script did not load".to_string(),
                    ErrorEvent::message,
                );
                settle(Answer::Failed(message));
            })
        };
        let on_timeout = {
            let settle = Rc::clone(&settle);
            Closure::<dyn FnMut()>::new(move || settle(Answer::TimedOut))
        };

        let worker = self.worker();
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        let millis = i32::try_from(limit.as_millis()).unwrap_or(i32::MAX);
        let timer = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                on_timeout.as_ref().unchecked_ref(),
                millis,
            )
            .ok();
        let _listeners = Listeners {
            worker: worker.clone(),
            window,
            timer,
            _on_message: on_message,
            _on_error: on_error,
            _on_timeout: on_timeout,
        };

        // The promise never rejects (no callback calls `reject`).
        let _ = JsFuture::from(promise).await;
        answer
            .borrow_mut()
            .take()
            .unwrap_or_else(|| Answer::Failed("runner settled without an answer".into()))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(worker) = self.0.take() {
            worker.terminate();
        }
    }
}

/// Records the first answer and resolves the promise; later answers (a
/// timer firing just after the message) are ignored.
fn settle_once(slot: &RefCell<Option<Answer>>, resolve: &Function, answer: Answer) {
    let mut slot = slot.borrow_mut();
    if slot.is_none() {
        *slot = Some(answer);
        let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
    }
}

/// The callbacks of one wait, detached from the worker and the timer when
/// dropped.
struct Listeners {
    worker: Worker,
    window: Window,
    timer: Option<i32>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(Event)>,
    _on_timeout: Closure<dyn FnMut()>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        if let Some(timer) = self.timer {
            self.window.clear_timeout_with_handle(timer);
        }
    }
}
