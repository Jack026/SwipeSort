use super::*;
use Screen::{Bin, Review};
pub struct Ui {
    pub clicks: HashMap<i32, &'static str>,
    views: HashMap<&'static str, GlobalRef>,
    draw: HashMap<&'static str, i32>,
}
impl Ui {
    pub fn new(e: &mut JNIEnv, a: &JObject) -> R<Self> {
        let resources = e
            .call_method(a, "getResources", "()Landroid/content/res/Resources;", &[])?
            .l()?;
        let pkg = e.new_string("app.swipesort.local")?;
        let id = |e: &mut JNIEnv, kind: &str, name: &str| -> R<i32> {
            let k = e.new_string(kind)?;
            let n = e.new_string(name)?;
            let value = e
                .call_method(
                    &resources,
                    "getIdentifier",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                    &[V::Object(&n), V::Object(&k), V::Object(&pkg)],
                )?
                .i()?;
            if value == 0 {
                return Err(jni::errors::Error::NullPtr("Resource missing"));
            }
            Ok(value)
        };
        let layout = id(e, "layout", "main")?;
        e.call_method(a, "setContentView", "(I)V", &[V::Int(layout)])?;
        let mut ui = Self {
            clicks: HashMap::new(),
            views: HashMap::new(),
            draw: HashMap::new(),
        };
        for key in [
            "ink", "purple", "plain", "green", "red", "surface", "white", "dim",
        ] {
            ui.draw.insert(key, id(e, "drawable", key)?);
        }
        let buttons = [
            "trash", "access", "all", "photos", "videos", "play", "start", "left", "undo", "right",
            "primary", "close",
        ];
        for key in buttons.into_iter().chain([
            "title",
            "tabs",
            "status",
            "body",
            "card",
            "loading",
            "picture",
            "info",
            "badge",
            "empty",
            "hero",
            "description",
            "detail",
            "actions",
            "player",
            "video",
        ]) {
            let n = id(e, "id", key)?;
            let v = e
                .call_method(a, "findViewById", "(I)Landroid/view/View;", &[V::Int(n)])?
                .l()?;
            if buttons.contains(&key) {
                e.call_method(
                    &v,
                    "setOnClickListener",
                    "(Landroid/view/View$OnClickListener;)V",
                    &[V::Object(a)],
                )?;
                ui.clicks.insert(n, key);
            }
            if key == "card" {
                e.call_method(
                    &v,
                    "setOnTouchListener",
                    "(Landroid/view/View$OnTouchListener;)V",
                    &[V::Object(a)],
                )?;
                e.call_method(&v, "setClipToOutline", "(Z)V", &[V::Bool(1)])?;
            }
            ui.views.insert(key, e.new_global_ref(v)?);
        }
        let controller = e.new_object(
            "android/widget/MediaController",
            "(Landroid/content/Context;)V",
            &[V::Object(a)],
        )?;
        e.call_method(
            ui.v("video"),
            "setMediaController",
            "(Landroid/widget/MediaController;)V",
            &[V::Object(&controller)],
        )?;
        Ok(ui)
    }
    fn v(&self, k: &str) -> &JObject<'static> {
        self.views[k].as_obj()
    }
    pub fn text(&self, e: &mut JNIEnv, key: &str, s: &str) -> R<()> {
        let t = e.new_string(s)?;
        e.call_method(
            self.v(key),
            "setText",
            "(Ljava/lang/CharSequence;)V",
            &[V::Object(&t)],
        )?;
        Ok(())
    }
    fn show(&self, e: &mut JNIEnv, key: &str, visible: bool) -> R<()> {
        e.call_method(
            self.v(key),
            "setVisibility",
            "(I)V",
            &[V::Int(if visible { 0 } else { 8 })],
        )?;
        Ok(())
    }
    fn style(&self, e: &mut JNIEnv, key: &str, bg: &str, fg: u32) -> R<()> {
        e.call_method(
            self.v(key),
            "setBackgroundResource",
            "(I)V",
            &[V::Int(self.draw[bg])],
        )?;
        e.call_method(self.v(key), "setTextColor", "(I)V", &[V::Int(fg as i32)])?;
        Ok(())
    }
    fn enabled(&self, e: &mut JNIEnv, key: &str, on: bool) -> R<()> {
        e.call_method(self.v(key), "setEnabled", "(Z)V", &[V::Bool(on as u8)])?;
        e.call_method(
            self.v(key),
            "setAlpha",
            "(F)V",
            &[V::Float(if on { 1.0 } else { 0.4 })],
        )?;
        Ok(())
    }
    pub fn picture(&self, e: &mut JNIEnv, obj: &JObject) -> R<()> {
        e.call_method(
            self.v("picture"),
            "setImageBitmap",
            "(Landroid/graphics/Bitmap;)V",
            &[V::Object(obj)],
        )?;
        Ok(())
    }
    fn offset(&self, e: &mut JNIEnv, x: f32, w: f32) -> R<()> {
        let card = self.v("card");
        let proportion = x / w.max(1.);
        e.call_method(card, "setTranslationX", "(F)V", &[V::Float(x)])?;
        e.call_method(card, "setRotation", "(F)V", &[V::Float(proportion * 11.)])?;
        self.show(e, "badge", proportion.abs() > 0.055)?;
        if proportion.abs() > 0.055 {
            let right = x > 0.;
            self.text(e, "badge", if right { "KEEP" } else { "QUEUE" })?;
            self.style(
                e,
                "badge",
                if right { "green" } else { "red" },
                if right { 0xff12523b } else { 0xff972b26 },
            )?;
            e.call_method(
                self.v("badge"),
                "setAlpha",
                "(F)V",
                &[V::Float((proportion.abs() * 3.9).min(1.0))],
            )?;
        }
        Ok(())
    }
    fn spring(&self, e: &mut JNIEnv) -> R<()> {
        self.show(e, "badge", false)?;
        let animator = e
            .call_method(
                self.v("card"),
                "animate",
                "()Landroid/view/ViewPropertyAnimator;",
                &[],
            )?
            .l()?;
        for m in ["translationX", "rotation"] {
            e.call_method(
                &animator,
                m,
                "(F)Landroid/view/ViewPropertyAnimator;",
                &[V::Float(0.)],
            )?;
        }
        e.call_method(
            &animator,
            "setDuration",
            "(J)Landroid/view/ViewPropertyAnimator;",
            &[V::Long(150)],
        )?;
        e.call_method(&animator, "start", "()V", &[])?;
        Ok(())
    }
}
fn date(e: &mut JNIEnv, seconds: i64) -> R<String> {
    if seconds <= 0 {
        return Ok("Unknown date".into());
    }
    let format = e
        .call_static_method(
            "java/text/DateFormat",
            "getDateInstance",
            "(I)Ljava/text/DateFormat;",
            &[V::Int(2)],
        )?
        .l()?;
    let t = e.new_object(
        "java/util/Date",
        "(J)V",
        &[V::Long(seconds.saturating_mul(1000))],
    )?;
    let result = e
        .call_method(
            &format,
            "format",
            "(Ljava/util/Date;)Ljava/lang/String;",
            &[V::Object(&t)],
        )?
        .l()?;
    read_string(e, result)
}
impl State {
    pub fn render(&mut self, e: &mut JNIEnv) -> R<()> {
        let d = &self.deck;
        let ui = &self.ui;
        let deck = d.screen == Screen::Deck;
        let review = d.screen == Review;
        let bin = d.screen == Bin;
        let ready = self.access.any() && !self.scanning;
        let current = d.current().filter(|_| ready);
        let present = current.is_some();
        let n = d.pending.len();
        let bytes: i64 = d.pending.iter().map(|&i| d.items[i].size).sum();
        self.drag = None;
        self.loaded = false;
        ui.offset(e, 0., 1.)?;
        ui.text(
            e,
            "title",
            if deck {
                "SwipeSort"
            } else if review {
                "Review"
            } else {
                "Trash"
            },
        )?;
        ui.text(e, "trash", if deck { "Trash" } else { "Back" })?;
        ui.show(e, "trash", self.access.any())?;
        ui.show(e, "access", deck && !self.scanning)?;
        ui.text(
            e,
            "access",
            if self.access.part {
                "Select"
            } else if self.access.any() {
                "Access"
            } else {
                "Settings"
            },
        )?;
        ui.show(e, "tabs", ready && deck)?;
        for (i, tab) in ["all", "photos", "videos"].iter().enumerate() {
            let selected = d.filter as usize == i;
            ui.style(
                e,
                tab,
                if selected { "ink" } else { "plain" },
                if selected { 0xffffffff } else { 0xff35334c },
            )?;
        }
        let num = d.indices.len();
        let remaining = num.saturating_sub(d.pos);
        let status = if self.scanning {
            "Looking for photos and videos…".into()
        } else if !ready {
            "Private  •  On this device only".into()
        } else if !deck && present {
            if review {
                format!("{} of {}   •   {} selected", d.pos + 1, num, size(bytes))
            } else {
                format!("{} of {}   •   Android Trash", d.pos + 1, num)
            }
        } else if bin {
            "Android Trash".into()
        } else if self.incomplete {
            "Some media could not be loaded".into()
        } else {
            format!(
                "{} of {} sorted{}   •   {} queued",
                d.total - remaining,
                d.total,
                if self.access.part { " (limited)" } else { "" },
                n
            )
        };
        ui.text(e, "status", &status)?;
        ui.show(e, "card", present)?;
        ui.show(e, "empty", !present)?;
        ui.show(
            e,
            "actions",
            present || (ready && deck && !d.history.is_empty()),
        )?;
        ui.show(e, "left", present)?;
        ui.show(e, "right", present)?;
        ui.text(e, "left", if deck { "← Queue" } else { "← Prev" })?;
        ui.text(e, "right", if deck { "Keep →" } else { "Next →" })?;
        ui.text(
            e,
            "undo",
            if deck {
                "Undo"
            } else if review {
                "Remove"
            } else {
                "Back"
            },
        )?;
        ui.enabled(e, "undo", !deck || !d.history.is_empty())?;
        ui.enabled(e, "left", deck || d.pos > 0)?;
        ui.enabled(e, "right", deck || remaining > 1)?;
        ui.style(
            e,
            "left",
            if deck { "red" } else { "plain" },
            if deck { 0xff972b26 } else { 0xff252439 },
        )?;
        ui.style(
            e,
            "right",
            if deck { "green" } else { "plain" },
            if deck { 0xff12523b } else { 0xff252439 },
        )?;
        let button = if deck {
            format!("Review queue  ·  {n}")
        } else if review && n > LIMIT {
            format!("Move first {LIMIT} to Trash")
        } else if review {
            format!("Move {n} to Trash")
        } else {
            "Restore this item".into()
        };
        ui.show(e, "primary", ready && (present || n > 0 && deck))?;
        ui.text(e, "primary", &button)?;
        ui.enabled(e, "primary", !deck || n > 0)?;
        ui.picture(e, &JObject::null())?;
        if let Some(f) = current {
            let stamp = date(e, f.added)?;
            let duration = if f.video {
                let sec = f.duration / 1000;
                format!("   •   {}:{:02}", sec / 60, sec % 60)
            } else {
                String::new()
            };
            ui.text(
                e,
                "info",
                &format!("{}   •   {}{}", stamp, size(f.size), duration),
            )?;
            let detail = if bin && f.expires > 0 {
                format!("Expires around {}   ·   {}", date(e, f.expires)?, f.name)
            } else if bin {
                "Android removes expired items automatically".into()
            } else if review {
                format!("Android clears Trash after a limited time  ·  {}", f.name)
            } else {
                f.name.clone()
            };
            ui.text(e, "detail", &detail)?;
            ui.show(e, "play", f.video && !bin)?;
            ui.text(e, "loading", "Loading preview…")?;
            self.jobs.invalidate();
            for &index in d.indices.iter().skip(d.pos).take(3) {
                let candidate = &d.items[index];
                if let Some((_, bm)) = self.cache.iter().find(|(key, _)| *key == candidate.key) {
                    if f.key == candidate.key {
                        ui.picture(e, bm.as_obj())?;
                        ui.text(e, "loading", "")?;
                        self.loaded = true;
                    }
                } else {
                    self.jobs.post(Job::Picture(candidate.clone()));
                }
            }
        } else {
            let (hero, description, action, foot) = if self.scanning {
                (
                    "Opening gallery",
                    "Your media stays on this device.",
                    "",
                    "",
                )
            } else if !ready {
                ("Sort with a swipe","Swipe left to queue a photo or video. Swipe right to keep it. Review your queue before anything moves to Android Trash.",if self.asked{"Open settings"}else{"Choose media access"},"No uploads or permanent delete button")
            } else if self.incomplete {
                (
                    "Gallery unavailable",
                    "Check your media permissions or reconnect external storage.",
                    "Try again",
                    "",
                )
            } else if bin {
                (
                    "No visible items",
                    "Android clears expired items. Some gallery apps use a separate bin.",
                    "Back to gallery",
                    "",
                )
            } else if d.total == 0 {
                (
                    "Nothing to sort",
                    "Try another filter or check which files this app can access.",
                    "Refresh",
                    "",
                )
            } else if n > 0 {
                (
                    "All sorted",
                    "Review your queue when ready. Android will ask before moving files.",
                    "Revisit kept items",
                    "No files have been moved by these swipes.",
                )
            } else {
                (
                    "All sorted",
                    "You can go through your kept items again whenever you like.",
                    "Revisit kept items",
                    "",
                )
            };
            ui.text(e, "hero", hero)?;
            ui.text(e, "description", description)?;
            ui.text(e, "start", action)?;
            ui.show(e, "start", !action.is_empty())?;
            ui.text(e, "detail", foot)?;
        }
        Ok(())
    }
    pub fn touch(&mut self, e: &mut JNIEnv, event: &JObject) -> R<()> {
        if self.scanning
            || self.busy
            || self.playing
            || self.deck.screen != Screen::Deck
            || self.deck.current().is_none()
        {
            return Ok(());
        }
        let action = e.call_method(event, "getActionMasked", "()I", &[])?.i()?;
        let x = e.call_method(event, "getRawX", "()F", &[])?.f()?;
        let y = e.call_method(event, "getRawY", "()F", &[])?.f()?;
        let width = e
            .call_method(self.ui.v("card"), "getWidth", "()I", &[])?
            .i()? as f32;
        if action == 0 {
            let anim = e
                .call_method(
                    self.ui.v("card"),
                    "animate",
                    "()Landroid/view/ViewPropertyAnimator;",
                    &[],
                )?
                .l()?;
            e.call_method(&anim, "cancel", "()V", &[])?;
            self.drag = Some((x, y));
            return Ok(());
        }
        if let Some((sx, sy)) = self.drag {
            if action == 2 {
                self.ui.offset(e, (x - sx) * 0.86, width)?
            } else {
                self.drag = None;
                if let Some(c) = swipe(x - sx, y - sy, width).filter(|_| action == 1) {
                    self.ui.offset(e, 0., width)?;
                    self.act(e, c)?;
                } else {
                    self.ui.spring(e)?
                }
            }
        }
        Ok(())
    }
    pub fn play(&mut self, e: &mut JNIEnv) -> R<()> {
        if let Some(f) = self.deck.current().filter(|f| f.video && !f.trash) {
            let uri = media::parse(e, &f.uri)?;
            self.playing = true;
            self.ui.show(e, "player", true)?;
            e.call_method(
                self.ui.v("video"),
                "setVideoURI",
                "(Landroid/net/Uri;)V",
                &[V::Object(&uri)],
            )?;
            e.call_method(self.ui.v("video"), "start", "()V", &[])?;
        }
        Ok(())
    }
    pub fn stop(&mut self, e: &mut JNIEnv) -> R<()> {
        if self.playing {
            self.playing = false;
            self.ui.show(e, "player", false)?;
            e.call_method(self.ui.v("video"), "stopPlayback", "()V", &[])?;
        }
        Ok(())
    }
}
