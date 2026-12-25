mod media;
mod model;
mod ui;
use jni::{
    errors::Result as R,
    objects::{GlobalRef, JObject, JString, JValue as V},
    JNIEnv,
};
use media::Access;
use model::*;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    },
};
use ui::*;
fn clear(e: &JNIEnv) {
    if e.exception_check().unwrap_or(false) {
        let _ = e.exception_clear();
    }
}
fn read_string(e: &mut JNIEnv, s: JObject) -> R<String> {
    let s = JString::from(s);
    let st = e.get_string(&s)?;
    Ok(st.into())
}
fn toast(e: &mut JNIEnv, a: &JObject, msg: &str) -> R<()> {
    let s = e.new_string(msg)?;
    let t = e
        .call_static_method(
            "android/widget/Toast",
            "makeText",
            "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
            &[V::Object(a), V::Object(&s), V::Int(0)],
        )?
        .l()?;
    e.call_method(t, "show", "()V", &[])?;
    Ok(())
}
enum Job {
    Scan(Access),
    Picture(Item),
    Validate(Vec<Item>),
    Write(PathBuf, String),
}
enum Reply {
    Rows(Vec<Item>, bool),
    Pic(String, Option<GlobalRef>),
    Checked(Vec<Item>, bool),
    DiskError,
}
struct Tasks {
    send: mpsc::Sender<(usize, Job)>,
    rx: mpsc::Receiver<(usize, Reply)>,
    seq: Arc<AtomicUsize>,
}
impl Tasks {
    fn start(e: &mut JNIEnv, a: &JObject) -> R<Self> {
        let (send, jobs) = mpsc::channel::<(usize, Job)>();
        let (back, rx) = mpsc::channel();
        let seq = Arc::new(AtomicUsize::new(0));
        let active = seq.clone();
        let vm = e.get_java_vm()?;
        let classes = media::Classes::load(e)?;
        let activity = e.new_global_ref(a)?;
        std::thread::spawn(move || {
            let Ok(mut env) = vm.attach_current_thread() else {
                return;
            };
            for (n, j) in jobs {
                let reply = if let Job::Write(path, body) = j {
                    let temp = path.with_extension("tmp");
                    if fs::write(&temp, body)
                        .and_then(|_| fs::rename(&temp, path))
                        .is_ok()
                    {
                        continue;
                    }
                    Reply::DiskError
                } else {
                    if n != active.load(Ordering::Acquire) {
                        continue;
                    }
                    match j {
                        Job::Scan(p) => {
                            let (v, incomplete) =
                                media::catalog(&classes, &mut env, activity.as_obj(), p)
                                    .unwrap_or((vec![], true));
                            Reply::Rows(v, incomplete)
                        }
                        Job::Picture(f) => {
                            let bm = env
                                .with_local_frame(24, |e| {
                                    media::thumbnail(&classes, e, activity.as_obj(), &f)
                                })
                                .ok();
                            Reply::Pic(f.key, bm)
                        }
                        Job::Validate(items) => {
                            let valid =
                                media::validate(&classes, &mut env, activity.as_obj(), &items)
                                    .unwrap_or(false);
                            Reply::Checked(items, valid)
                        }
                        Job::Write(_, _) => unreachable!(),
                    }
                };
                clear(&env);
                if back.send((n, reply)).is_err() {
                    break;
                }
                let _ = env.call_method(
                    &activity,
                    "runOnUiThread",
                    "(Ljava/lang/Runnable;)V",
                    &[V::Object(activity.as_obj())],
                );
                clear(&env);
            }
        });
        Ok(Self { send, rx, seq })
    }
    fn invalidate(&self) {
        self.seq.fetch_add(1, Ordering::AcqRel);
    }
    fn post(&self, j: Job) {
        let _ = self.send.send((self.seq.load(Ordering::Acquire), j));
    }
}
struct State {
    a: GlobalRef,
    ui: Ui,
    deck: Deck,
    path: PathBuf,
    jobs: Tasks,
    access: Access,
    asked: bool,
    scanning: bool,
    incomplete: bool,
    busy: bool,
    playing: bool,
    active: bool,
    drag: Option<(f32, f32)>,
    cache: VecDeque<(String, GlobalRef)>,
    loaded: bool,
    submitted: Vec<Item>,
    approved: Option<bool>,
}
impl State {
    fn new(e: &mut JNIEnv, a: &JObject) -> R<Self> {
        let folder = e
            .call_method(a, "getNoBackupFilesDir", "()Ljava/io/File;", &[])?
            .l()?;
        let path = e
            .call_method(folder, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path = PathBuf::from(read_string(e, path)?).join("session-v1");
        let mut deck = Deck::default();
        if let Ok(s) = fs::read_to_string(&path) {
            deck.load(&s)
        }
        Ok(Self {
            a: e.new_global_ref(a)?,
            ui: Ui::new(e, a)?,
            deck,
            path,
            jobs: Tasks::start(e, a)?,
            access: Access::default(),
            asked: false,
            scanning: false,
            incomplete: false,
            busy: false,
            playing: false,
            active: false,
            drag: None,
            cache: VecDeque::new(),
            loaded: false,
            submitted: vec![],
            approved: None,
        })
    }
    fn save(&self) {
        self.jobs
            .post(Job::Write(self.path.clone(), self.deck.save()))
    }
    fn notify(&self, e: &mut JNIEnv, msg: &str) -> R<()> {
        toast(e, self.a.as_obj(), msg)
    }
    fn scan(&mut self, e: &mut JNIEnv) -> R<()> {
        self.access = media::permissions(e, self.a.as_obj())?;
        self.cache.clear();
        self.incomplete = false;
        self.busy = false;
        self.scanning = self.access.any();
        self.drag = None;
        self.jobs.invalidate();
        if self.scanning {
            self.jobs.post(Job::Scan(self.access))
        } else {
            self.deck.items.clear();
            self.deck.switch(Screen::Deck)
        }
        self.render(e)
    }
    fn drain(&mut self, e: &mut JNIEnv) -> R<()> {
        while let Ok((n, reply)) = self.jobs.rx.try_recv() {
            if matches!(reply, Reply::DiskError) {
                self.notify(e, "Could not save your sorting progress.")?;
                continue;
            }
            if n != self.jobs.seq.load(Ordering::Acquire) || !self.active {
                continue;
            }
            match reply {
                Reply::Rows(rows, incomplete) => {
                    self.scanning = false;
                    self.incomplete = incomplete;
                    self.deck.items = rows;
                    if let Some(trashing) = self.approved.take() {
                        let mut count = 0;
                        for sent in &self.submitted {
                            if self
                                .deck
                                .items
                                .iter()
                                .any(|f| f.uri == sent.uri && f.trash == trashing)
                            {
                                count += 1;
                                self.deck.choices.remove(&sent.key);
                            }
                        }
                        let message = if count != self.submitted.len() || count == 0 {
                            "Android finished. Check your gallery for the result.".into()
                        } else if trashing {
                            format!("Moved {count} to Trash")
                        } else {
                            "Restored to your gallery".into()
                        };
                        self.notify(e, &message)?;
                        self.submitted.clear();
                        self.deck.pos = 0;
                    }
                    self.deck.reconcile();
                    self.save();
                    self.render(e)?;
                }
                Reply::Pic(k, bm) => {
                    let current = self.deck.current().is_some_and(|f| f.key == k);
                    if let Some(bm) = bm {
                        if current {
                            self.ui.picture(e, bm.as_obj())?;
                            self.ui.text(e, "loading", "")?;
                            self.loaded = true;
                        }
                        self.cache.push_back((k, bm));
                        while self.cache.len() > 4 {
                            self.cache.pop_front();
                        }
                    } else if current {
                        self.ui.text(
                            e,
                            "loading",
                            "Preview unavailable\nKeep it or try again later",
                        )?;
                    }
                }
                Reply::Checked(items, ok) => {
                    if !ok {
                        self.notify(e, "An item changed. Please review the refreshed list.")?;
                        self.scan(e)?;
                        continue;
                    }
                    let trash = self.deck.screen == Screen::Review;
                    if media::confirm(e, self.a.as_obj(), &items, trash).is_err() {
                        clear(e);
                        self.notify(
                            e,
                            "Android could not open this request. Nothing was submitted.",
                        )?;
                        self.busy = false;
                        self.render(e)?;
                    } else {
                        self.submitted = items;
                    }
                }
                Reply::DiskError => (),
            }
        }
        Ok(())
    }
    fn act(&mut self, e: &mut JNIEnv, choice: Choice) -> R<()> {
        if self.busy || self.scanning || self.playing || self.deck.current().is_none() {
            return Ok(());
        }
        if choice == Choice::Queue && !self.loaded {
            return self.notify(e, "Wait for the preview before queuing this item.");
        }
        if !self.deck.decide(choice) {
            return self.notify(e, "Review the first 100 items before queuing more.");
        }
        self.save();
        self.render(e)
    }
    fn begin(&mut self, e: &mut JNIEnv) -> R<()> {
        let plan = self.deck.planned();
        if plan.is_empty() {
            return Ok(());
        }
        self.busy = true;
        self.jobs.invalidate();
        self.ui.text(e, "primary", "Checking selection…")?;
        self.jobs.post(Job::Validate(plan));
        Ok(())
    }
    fn click(&mut self, e: &mut JNIEnv, name: &str) -> R<()> {
        if name == "close" {
            return self.stop(e);
        }
        if self.scanning || self.busy || self.playing || !self.active {
            return Ok(());
        }
        use Screen::*;
        match name {
            "start" if !self.access.any() => {
                if self.asked {
                    return media::settings(e, self.a.as_obj());
                }
                self.asked = true;
                return media::request(e, self.a.as_obj());
            }
            "access" => {
                if self.access.part || self.access.photo != self.access.video {
                    self.asked = true;
                    return media::request(e, self.a.as_obj());
                }
                return media::settings(e, self.a.as_obj());
            }
            "start" if self.deck.screen != Deck => self.deck.switch(Deck),
            "start" if self.incomplete || self.deck.total == 0 => return self.scan(e),
            "start" => {
                self.deck.reset_kept();
                self.save();
            }
            "trash" => self
                .deck
                .switch(if self.deck.screen == Deck { Bin } else { Deck }),
            "all" | "photos" | "videos" => {
                self.deck.filter = match name {
                    "photos" => 1,
                    "videos" => 2,
                    _ => 0,
                };
                self.deck.switch(Deck);
            }
            "left" | "right" if self.deck.screen == Deck => {
                return self.act(
                    e,
                    if name == "left" {
                        Choice::Queue
                    } else {
                        Choice::Keep
                    },
                )
            }
            "left" => {
                self.deck.pos = self.deck.pos.saturating_sub(1);
            }
            "right" => {
                if self.deck.pos + 1 < self.deck.indices.len() {
                    self.deck.pos += 1
                }
            }
            "undo" => {
                match self.deck.screen {
                    Deck => self.deck.undo(),
                    Review => self.deck.unqueue(),
                    Bin => self.deck.switch(Deck),
                }
                self.save();
            }
            "play" => return self.play(e),
            "primary" if self.deck.screen == Deck => {
                if self.deck.pending.is_empty() {
                    return Ok(());
                }
                self.deck.switch(Review);
            }
            "primary" => return self.begin(e),
            _ => return Ok(()),
        }
        self.render(e)
    }
    fn back(&mut self, e: &mut JNIEnv) -> R<()> {
        if self.playing {
            return self.stop(e);
        }
        if self.deck.screen != Screen::Deck {
            self.busy = false;
            self.deck.switch(Screen::Deck);
            self.render(e)
        } else {
            e.call_method(&self.a, "finish", "()V", &[])?;
            Ok(())
        }
    }
}
thread_local! {static APP:RefCell<Option<State>>=const{RefCell::new(None)};}
fn with_app(e: &mut JNIEnv, a: &JObject, task: impl FnOnce(&mut State, &mut JNIEnv) -> R<()>) {
    APP.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return;
        };
        let Some(s) = state.as_mut() else { return };
        if !e.is_same_object(&s.a, a).unwrap_or(false) {
            return;
        }
        if task(s, e).is_err() {
            clear(e);
            s.busy = false;
            let _ = toast(e, a, "This action is unavailable. Please reopen SwipeSort.");
            clear(e);
        }
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_create(
    mut e: JNIEnv,
    a: JObject,
    _bundle: JObject,
) {
    match State::new(&mut e, &a) {
        Ok(s) => APP.with(|c| *c.borrow_mut() = Some(s)),
        Err(_) => {
            clear(&e);
            let _ = toast(&mut e, &a, "Could not start SwipeSort");
            clear(&e);
        }
    }
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_resume(mut e: JNIEnv, a: JObject) {
    with_app(&mut e, &a, |s, e| {
        s.active = true;
        s.scan(e)
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_pause(mut e: JNIEnv, a: JObject) {
    with_app(&mut e, &a, |s, e| {
        s.active = false;
        s.jobs.invalidate();
        s.drag = None;
        s.stop(e)
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_destroy(e: JNIEnv, a: JObject) {
    APP.with(|c| {
        let mut app = c.borrow_mut();
        if app
            .as_ref()
            .is_some_and(|s| e.is_same_object(&s.a, &a).unwrap_or(false))
        {
            *app = None
        }
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_result(
    mut e: JNIEnv,
    a: JObject,
    code: i32,
    result: i32,
    _intent: JObject,
) {
    with_app(&mut e, &a, |s, e| {
        if matches!(code, media::TRASH | media::RESTORE) {
            s.busy = false;
            if result == -1 {
                s.approved = Some(code == media::TRASH)
            } else {
                s.submitted.clear();
                s.notify(e, "Cancelled. No changes made.")?
            }
        }
        Ok(())
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_run(mut e: JNIEnv, a: JObject) {
    with_app(&mut e, &a, |s, e| s.drain(e));
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_onClick(
    mut e: JNIEnv,
    a: JObject,
    v: JObject,
) {
    with_app(&mut e, &a, |s, e| {
        let id = e.call_method(&v, "getId", "()I", &[])?.i()?;
        if let Some(&name) = s.ui.clicks.get(&id) {
            s.click(e, name)?;
        }
        Ok(())
    });
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_onBackPressed(
    mut e: JNIEnv,
    a: JObject,
) {
    with_app(&mut e, &a, |s, e| s.back(e));
}
#[no_mangle]
pub extern "system" fn Java_app_swipesort_local_MainActivity_onTouch(
    mut e: JNIEnv,
    a: JObject,
    _v: JObject,
    motion: JObject,
) -> u8 {
    with_app(&mut e, &a, |s, e| s.touch(e, &motion));
    1
}
