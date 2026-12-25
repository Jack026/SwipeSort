// All MediaStore and permission calls use public Android framework APIs.
use super::*;
use jni::objects::JObjectArray;
pub const TRASH: i32 = 71;
pub const RESTORE: i32 = 72;
const LEGACY: &str = "android.permission.READ_EXTERNAL_STORAGE";
const PHOTO: &str = "android.permission.READ_MEDIA_IMAGES";
const VIDEO: &str = "android.permission.READ_MEDIA_VIDEO";
const PART: &str = "android.permission.READ_MEDIA_VISUAL_USER_SELECTED";

#[derive(Default, Clone, Copy)]
pub struct Access {
    pub photo: bool,
    pub video: bool,
    pub part: bool,
}
impl Access {
    pub fn any(self) -> bool {
        self.photo || self.video || self.part
    }
}
pub fn version(e: &mut JNIEnv) -> R<i32> {
    e.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()
}
fn granted(e: &mut JNIEnv, a: &JObject, p: &str) -> R<bool> {
    let s = e.new_string(p)?;
    Ok(e.call_method(
        a,
        "checkSelfPermission",
        "(Ljava/lang/String;)I",
        &[V::Object(&s)],
    )?
    .i()?
        == 0)
}
pub fn permissions(e: &mut JNIEnv, a: &JObject) -> R<Access> {
    let api = version(e)?;
    if api <= 32 {
        let yes = granted(e, a, LEGACY)?;
        return Ok(Access {
            photo: yes,
            video: yes,
            part: false,
        });
    }
    let photo = granted(e, a, PHOTO)?;
    let video = granted(e, a, VIDEO)?;
    Ok(Access {
        photo,
        video,
        part: api >= 34 && !(photo && video) && granted(e, a, PART)?,
    })
}
fn strings<'a>(e: &mut JNIEnv<'a>, list: &[&str]) -> R<JObjectArray<'a>> {
    let arr = e.new_object_array(list.len() as i32, "java/lang/String", JObject::null())?;
    for (i, v) in list.iter().enumerate() {
        let s = e.new_string(*v)?;
        e.set_object_array_element(&arr, i as i32, &s)?;
    }
    Ok(arr)
}
pub fn request(e: &mut JNIEnv, a: &JObject) -> R<()> {
    let perms = match version(e)? {
        ..=32 => vec![LEGACY],
        33 => vec![PHOTO, VIDEO],
        _ => vec![PHOTO, VIDEO, PART],
    };
    let list = strings(e, &perms)?;
    e.call_method(
        a,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[V::Object(&list), V::Int(51)],
    )?;
    Ok(())
}
pub fn settings(e: &mut JNIEnv, a: &JObject) -> R<()> {
    let action = e.new_string("android.settings.APPLICATION_DETAILS_SETTINGS")?;
    let address = parse(e, "package:app.swipesort.local")?;
    let intent = e.new_object(
        "android/content/Intent",
        "(Ljava/lang/String;Landroid/net/Uri;)V",
        &[V::Object(&action), V::Object(&address)],
    )?;
    e.call_method(
        a,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[V::Object(&intent)],
    )?;
    Ok(())
}
pub fn parse<'e>(e: &mut JNIEnv<'e>, s: &str) -> R<JObject<'e>> {
    let val = e.new_string(s)?;
    e.call_static_method(
        "android/net/Uri",
        "parse",
        "(Ljava/lang/String;)Landroid/net/Uri;",
        &[V::Object(&val)],
    )?
    .l()
}
// Resolve Android classes while the Activity's class loader is active.
// Only global references may be shared with the preview worker.
pub struct Classes {
    uri: GlobalRef,
    bundle: GlobalRef,
    size: GlobalRef,
}
impl Classes {
    pub fn load(e: &mut JNIEnv) -> R<Self> {
        let mut class = |name: &str| {
            let c = e.find_class(name)?;
            e.new_global_ref(c)
        };
        Ok(Self {
            uri: class("android/net/Uri")?,
            bundle: class("android/os/Bundle")?,
            size: class("android/util/Size")?,
        })
    }
    fn parse<'e>(&self, e: &mut JNIEnv<'e>, s: &str) -> R<JObject<'e>> {
        let val = e.new_string(s)?;
        e.call_static_method(
            &self.uri,
            "parse",
            "(Ljava/lang/String;)Landroid/net/Uri;",
            &[V::Object(&val)],
        )?
        .l()
    }
}
fn resolver<'e>(e: &mut JNIEnv<'e>, a: &JObject) -> R<JObject<'e>> {
    e.call_method(
        a,
        "getContentResolver",
        "()Landroid/content/ContentResolver;",
        &[],
    )?
    .l()
}
fn col(e: &mut JNIEnv, c: &JObject, n: i32) -> R<i64> {
    e.call_method(c, "getLong", "(I)J", &[V::Int(n)])?.j()
}
fn text_col(e: &mut JNIEnv, c: &JObject, n: i32) -> R<String> {
    let s = e
        .call_method(c, "getString", "(I)Ljava/lang/String;", &[V::Int(n)])?
        .l()?;
    if s.is_null() {
        return Ok(String::new());
    }
    read_string(e, s)
}
fn query(
    classes: &Classes,
    e: &mut JNIEnv,
    a: &JObject,
    video: bool,
    trash: bool,
    specific: Option<&str>,
) -> R<Vec<Item>> {
    let mut rows = Vec::new();
    let kind = if video { "video" } else { "images" };
    let base = format!("content://media/external/{kind}/media");
    let uri = classes.parse(e, specific.unwrap_or(&base))?;
    let mut columns = vec![
        "_id",
        "volume_name",
        "_size",
        "date_added",
        "date_modified",
        "generation_added",
        "_display_name",
        "date_expires",
        "is_pending",
        "is_trashed",
    ];
    if video {
        columns.push("duration")
    }
    let fields = strings(e, &columns)?;
    let r = resolver(e, a)?;
    let b = e.new_object(&classes.bundle, "()V", &[])?;
    let k = e.new_string("android:query-arg-match-trashed")?;
    e.call_method(
        &b,
        "putInt",
        "(Ljava/lang/String;I)V",
        &[V::Object(&k), V::Int(if trash { 3 } else { 2 })],
    )?;
    let c=e.call_method(r,"query","(Landroid/net/Uri;[Ljava/lang/String;Landroid/os/Bundle;Landroid/os/CancellationSignal;)Landroid/database/Cursor;",&[V::Object(&uri),V::Object(&fields),V::Object(&b),V::Object(&JObject::null())])?.l()?;
    if c.is_null() {
        return Err(jni::errors::Error::NullPtr("Media cursor"));
    }
    let res = (|| -> R<()> {
        while e.call_method(&c, "moveToNext", "()Z", &[])?.z()? {
            e.with_local_frame(12, |e| -> R<()> {
                if col(e, &c, 8)? != 0 || (col(e, &c, 9)? != 0) != trash {
                    return Ok(());
                }
                let volume = text_col(e, &c, 1)?;
                if volume.is_empty()
                    || !volume
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                {
                    return Ok(());
                }
                let id = col(e, &c, 0)?;
                let mut f = Item {
                    uri: format!("content://media/{volume}/{kind}/media/{id}"),
                    name: text_col(e, &c, 6)?,
                    video,
                    size: col(e, &c, 2)?.max(0),
                    added: col(e, &c, 3)?,
                    modified: col(e, &c, 4)?,
                    generation: col(e, &c, 5)?,
                    trash,
                    duration: if video { col(e, &c, 10)? } else { 0 },
                    expires: col(e, &c, 7)?,
                    key: String::new(),
                };
                f.identify();
                rows.push(f);
                Ok(())
            })?;
        }
        Ok(())
    })();
    if e.exception_check()? {
        e.exception_clear()?;
    }
    e.call_method(c, "close", "()V", &[])?;
    res?;
    Ok(rows)
}
pub fn catalog(
    classes: &Classes,
    e: &mut JNIEnv,
    a: &JObject,
    access: Access,
) -> R<(Vec<Item>, bool)> {
    let mut rows = vec![];
    let mut incomplete = false;
    for (video, allowed) in [(false, access.photo), (true, access.video)] {
        if !allowed && !access.part {
            continue;
        }
        for trash in [false, true] {
            match e.with_local_frame(40, |e| query(classes, e, a, video, trash, None)) {
                Ok(list) => rows.extend(list),
                Err(_) => {
                    clear(e);
                    incomplete = true;
                }
            }
        }
    }
    rows.sort_unstable_by(|a, b| b.added.cmp(&a.added).then_with(|| b.uri.cmp(&a.uri)));
    Ok((rows, incomplete))
}
pub fn validate(classes: &Classes, e: &mut JNIEnv, a: &JObject, chosen: &[Item]) -> R<bool> {
    let mut latest = vec![];
    for f in chosen {
        latest.extend(
            e.with_local_frame(40, |e| query(classes, e, a, f.video, f.trash, Some(&f.uri)))?,
        );
    }
    Ok(unchanged(chosen, &latest))
}
pub fn thumbnail(classes: &Classes, e: &mut JNIEnv, a: &JObject, item: &Item) -> R<GlobalRef> {
    let uri = classes.parse(e, &item.uri)?;
    let r = resolver(e, a)?;
    let size = e.new_object(&classes.size, "(II)V", &[V::Int(1080), V::Int(1280)])?;
    let bm=e.call_method(r,"loadThumbnail","(Landroid/net/Uri;Landroid/util/Size;Landroid/os/CancellationSignal;)Landroid/graphics/Bitmap;",&[V::Object(&uri),V::Object(&size),V::Object(&JObject::null())])?.l()?;
    if bm.is_null() {
        return Err(jni::errors::Error::NullPtr("Preview"));
    }
    e.new_global_ref(bm)
}
// The only media modification entry point. The system handles both directions.
pub fn confirm(e: &mut JNIEnv, a: &JObject, chosen: &[Item], to_trash: bool) -> R<()> {
    if chosen.is_empty() || chosen.len() > LIMIT || chosen.iter().any(|f| f.trash == to_trash) {
        return Err(jni::errors::Error::NullPtr("Invalid selection"));
    }
    let r = resolver(e, a)?;
    let list = e.new_object("java/util/ArrayList", "()V", &[])?;
    for f in chosen {
        e.with_local_frame(8, |e| -> R<()> {
            let uri = parse(e, &f.uri)?;
            e.call_method(&list, "add", "(Ljava/lang/Object;)Z", &[V::Object(&uri)])?;
            Ok(())
        })?;
    }
    let pending = e
        .call_static_method(
            "android/provider/MediaStore",
            "createTrashRequest",
            "(Landroid/content/ContentResolver;Ljava/util/Collection;Z)Landroid/app/PendingIntent;",
            &[V::Object(&r), V::Object(&list), V::Bool(to_trash as u8)],
        )?
        .l()?;
    let sender = e
        .call_method(
            pending,
            "getIntentSender",
            "()Landroid/content/IntentSender;",
            &[],
        )?
        .l()?;
    e.call_method(
        a,
        "startIntentSenderForResult",
        "(Landroid/content/IntentSender;ILandroid/content/Intent;III)V",
        &[
            V::Object(&sender),
            V::Int(if to_trash { TRASH } else { RESTORE }),
            V::Object(&JObject::null()),
            V::Int(0),
            V::Int(0),
            V::Int(0),
        ],
    )?;
    Ok(())
}
