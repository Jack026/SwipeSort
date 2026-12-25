//! Zero-dependency C-ABI wrapper around SwipeSort's shared `src/model.rs`.
//! Compiled as a static library (`libswipesort_ios.a`) for SwiftUI/PhotoKit on iOS.

#[path = "../../../src/model.rs"]
pub mod model;

use model::{Choice, Deck, Item, Screen};
use std::ffi::{CStr, CString};
use std::fmt::Write as _;
use std::os::raw::c_char;
use std::ptr;

fn cstr_to_str<'a>(p: *const c_char) -> &'a str {
    if p.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }
}

fn into_c_string(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

fn esc_json(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_item_json(out: &mut String, item: &Item) {
    out.push('{');
    out.push_str("\"uri\":");
    esc_json(out, &item.uri);
    out.push_str(",\"name\":");
    esc_json(out, &item.name);
    let _ = write!(
        out,
        ",\"video\":{},\"size\":{},\"added\":{},\"generation\":{},\"modified\":{},\"duration\":{},\"expires\":{},\"trash\":{},\"key\":",
        item.video,
        item.size,
        item.added,
        item.generation,
        item.modified,
        item.duration,
        item.expires,
        item.trash
    );
    esc_json(out, &item.key);
    out.push('}');
}

#[no_mangle]
pub extern "C" fn ss_deck_new() -> *mut Deck {
    Box::into_raw(Box::new(Deck::default()))
}

/// # Safety
/// `deck` must be a valid pointer returned by `ss_deck_new` or null.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_free(deck: *mut Deck) {
    if !deck.is_null() {
        drop(Box::from_raw(deck));
    }
}

/// # Safety
/// `ptr` must be a valid pointer returned by this library or null.
#[no_mangle]
pub unsafe extern "C" fn ss_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

/// # Safety
/// `deck` must be valid; `data` must be a valid null-terminated UTF-8 string or null.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_load(deck: *mut Deck, data: *const c_char) {
    if let Some(d) = deck.as_mut() {
        d.load(cstr_to_str(data));
    }
}

/// # Safety
/// `deck` must be valid. Returned pointer must be freed with `ss_string_free`.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_save(deck: *const Deck) -> *mut c_char {
    let Some(d) = deck.as_ref() else {
        return ptr::null_mut();
    };
    into_c_string(d.save())
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_clear_items(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.items.clear();
    }
}

/// # Safety
/// `deck` must be valid; `uri` and `name` must be valid null-terminated UTF-8 strings or null.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_push_item(
    deck: *mut Deck,
    uri: *const c_char,
    name: *const c_char,
    video: bool,
    size: i64,
    added: i64,
    modified: i64,
    duration: i64,
    trash: bool,
) {
    let Some(d) = deck.as_mut() else {
        return;
    };
    let mut item = Item {
        uri: cstr_to_str(uri).to_string(),
        name: cstr_to_str(name).to_string(),
        video,
        size,
        added,
        generation: 0,
        modified,
        duration,
        expires: 0,
        trash,
        key: String::new(),
    };
    item.identify();
    d.items.push(item);
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_rebuild(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.rebuild();
    }
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_reconcile(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.reconcile();
    }
}

/// # Safety
/// `deck` must be valid. `screen`: 0 = Deck, 1 = Review, 2 = Bin.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_switch_screen(deck: *mut Deck, screen: u8) {
    if let Some(d) = deck.as_mut() {
        let s = match screen {
            1 => Screen::Review,
            2 => Screen::Bin,
            _ => Screen::Deck,
        };
        d.switch(s);
    }
}

/// # Safety
/// `deck` must be valid. `filter`: 0 = All, 1 = Photos, 2 = Videos.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_set_filter(deck: *mut Deck, filter: u8) {
    if let Some(d) = deck.as_mut() {
        d.filter = if filter > 2 { 0 } else { filter };
        d.switch(Screen::Deck);
    }
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_step_pos(deck: *mut Deck, delta: i32) {
    if let Some(d) = deck.as_mut() {
        if delta < 0 {
            d.pos = d.pos.saturating_sub((-delta) as usize);
        } else if delta > 0 && d.pos + 1 < d.indices.len() {
            d.pos = (d.pos + delta as usize).min(d.indices.len() - 1);
        }
    }
}

/// # Safety
/// `deck` must be valid. `choice`: 0 = Keep, 1 = Queue.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_decide(deck: *mut Deck, choice: u8) -> bool {
    let Some(d) = deck.as_mut() else {
        return false;
    };
    let c = if choice == 1 {
        Choice::Queue
    } else {
        Choice::Keep
    };
    d.decide(c)
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_undo(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.undo();
    }
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_unqueue(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.unqueue();
    }
}

/// # Safety
/// `deck` must be valid.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_reset_kept(deck: *mut Deck) {
    if let Some(d) = deck.as_mut() {
        d.reset_kept();
    }
}

/// # Safety
/// `deck` must be valid. Remove decision keys that match the provided URI list after Trash succeeds.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_remove_uri(deck: *mut Deck, uri: *const c_char) {
    if let Some(d) = deck.as_mut() {
        let target = cstr_to_str(uri);
        d.choices
            .retain(|k, _| !k.starts_with(&format!("{target}|")));
        d.history.retain(|k| d.choices.contains_key(k));
    }
}

/// # Safety
/// `deck` must be valid. Returns a JSON snapshot allocated on the Rust heap.
/// Free with `ss_string_free`.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_snapshot_json(deck: *const Deck) -> *mut c_char {
    let Some(d) = deck.as_ref() else {
        return ptr::null_mut();
    };
    let screen_code: u8 = match d.screen {
        Screen::Deck => 0,
        Screen::Review => 1,
        Screen::Bin => 2,
    };
    let pending_bytes: i64 = d.pending.iter().map(|&i| d.items[i].size).sum();
    let decided_in_filter: usize = d.total.saturating_sub(d.indices.len());
    let mut out = String::with_capacity(512);
    let _ = write!(
        out,
        "{{\"screen\":{},\"filter\":{},\"pos\":{},\"total\":{},\"decided\":{},\"indicesCount\":{},\"pendingCount\":{},\"pendingBytes\":{},\"limit\":{},\"hasHistory\":{},\"current\":",
        screen_code,
        d.filter,
        d.pos,
        d.total,
        decided_in_filter,
        d.indices.len(),
        d.pending.len(),
        pending_bytes,
        model::LIMIT,
        !d.history.is_empty()
    );
    if let Some(item) = d.current() {
        write_item_json(&mut out, item);
    } else {
        out.push_str("null");
    }
    out.push_str(",\"next\":");
    if let Some(next_idx) = d.indices.get(d.pos + 1) {
        write_item_json(&mut out, &d.items[*next_idx]);
    } else {
        out.push_str("null");
    }
    out.push('}');
    into_c_string(out)
}

/// # Safety
/// `deck` must be valid. Returns a JSON array of planned items (`Deck::planned()`).
/// Free with `ss_string_free`.
#[no_mangle]
pub unsafe extern "C" fn ss_deck_planned_json(deck: *const Deck) -> *mut c_char {
    let Some(d) = deck.as_ref() else {
        return ptr::null_mut();
    };
    let plan = d.planned();
    let mut out = String::with_capacity(plan.len() * 128 + 2);
    out.push('[');
    for (idx, item) in plan.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        write_item_json(&mut out, item);
    }
    out.push(']');
    into_c_string(out)
}

/// # Safety
/// `deck` must be valid. Verifies whether the expected newline-delimited keys
/// still exist unchanged in the deck (and within `LIMIT`).
#[no_mangle]
pub unsafe extern "C" fn ss_deck_validate_keys(
    deck: *const Deck,
    expected_keys_nl: *const c_char,
) -> bool {
    let Some(d) = deck.as_ref() else {
        return false;
    };
    let raw = cstr_to_str(expected_keys_nl);
    let expected: Vec<Item> = raw
        .lines()
        .filter(|l| !l.is_empty())
        .map(|k| Item {
            key: k.to_string(),
            trash: false,
            ..Default::default()
        })
        .collect();
    model::unchanged(&expected, &d.items)
}

/// Returns `-1` for none, `0` for Keep, `1` for Queue.
#[no_mangle]
pub extern "C" fn ss_swipe_choice(x: f32, y: f32, width: f32) -> i8 {
    match model::swipe(x, y, width) {
        None => -1,
        Some(Choice::Keep) => 0,
        Some(Choice::Queue) => 1,
    }
}

/// Formats byte counts identically to Android. Free with `ss_string_free`.
#[no_mangle]
pub extern "C" fn ss_format_size(bytes: i64) -> *mut c_char {
    into_c_string(model::size(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn ffi_roundtrip_and_safety() {
        unsafe {
            let deck = ss_deck_new();
            let u1 = CString::new("ph://IMG-1/L0/001").unwrap();
            let n1 = CString::new("IMG_0001.HEIC").unwrap();
            let u2 = CString::new("ph://VID-2/L0/001").unwrap();
            let n2 = CString::new("CLIP_0002.MOV").unwrap();
            ss_deck_push_item(
                deck,
                u1.as_ptr(),
                n1.as_ptr(),
                false,
                2_500_000,
                100,
                100,
                0,
                false,
            );
            ss_deck_push_item(
                deck,
                u2.as_ptr(),
                n2.as_ptr(),
                true,
                12_000_000,
                200,
                200,
                14,
                false,
            );
            ss_deck_rebuild(deck);

            assert_eq!(ss_swipe_choice(120.0, 5.0, 320.0), 0);
            assert_eq!(ss_swipe_choice(-120.0, 5.0, 320.0), 1);
            assert_eq!(ss_swipe_choice(40.0, 2.0, 320.0), -1);

            assert!(ss_deck_decide(deck, 1)); // Queue IMG-1
            ss_deck_switch_screen(deck, 1); // Review

            let plan_ptr = ss_deck_planned_json(deck);
            let plan = CStr::from_ptr(plan_ptr).to_str().unwrap().to_owned();
            ss_string_free(plan_ptr);
            assert!(plan.contains("ph://IMG-1/L0/001"));
            assert!(plan.contains("IMG_0001.HEIC"));

            let key = CString::new("ph://IMG-1/L0/001|0|100|100|2500000").unwrap();
            assert!(ss_deck_validate_keys(deck, key.as_ptr()));
            let stale_key = CString::new("ph://IMG-1/L0/001|0|100|999|2500000").unwrap();
            assert!(!ss_deck_validate_keys(deck, stale_key.as_ptr()));

            let saved_ptr = ss_deck_save(deck);
            let saved = CStr::from_ptr(saved_ptr).to_str().unwrap().to_owned();
            ss_string_free(saved_ptr);
            assert!(saved.starts_with("Q ph://IMG-1/L0/001"));

            let sz_ptr = ss_format_size(12_000_000);
            let sz = CStr::from_ptr(sz_ptr).to_str().unwrap().to_owned();
            ss_string_free(sz_ptr);
            assert_eq!(sz, "12.0 MB");

            ss_deck_free(deck);
        }
    }
}
