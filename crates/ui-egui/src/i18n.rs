// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Interface text. Every string the window shows goes through [`t`] (the `tl!` macro) or, for a
//! count, [`tn`] (`tln!`), keyed by its English text and looked up in the catalogue of the
//! window's language (`mailcraft-i18n`). The window's language is set once a frame from the
//! owner's choice ([`set_current`]); the engine is told it through `Session::interface_language`.

use std::sync::atomic::{AtomicU8, Ordering};

// //// Neoffice — the engine's and a JMAP run's sentences, read back in the interface's language where they are drawn.
pub mod run_words;

pub use mailcraft_i18n::{AUTO, Lang, fmt};

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The region the window's dates are written for (`GB`), with the language ([`dated`], #978).
static REGION: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// The region the window's dates are written for from now on (`mailcraft_i18n::date::region_of`
/// the system's regional format).
pub fn set_region(region: Option<&str>) {
    let _held = hold_language();
    store_region(region);
}

/// What the window says dates in: its language, the way of its region.
pub fn dated() -> mailcraft_i18n::date::Dated {
    let _held = hold_language();
    let region = REGION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    mailcraft_i18n::date::Dated::new(load_current(), region.as_deref())
}

fn store_region(region: Option<&str>) {
    let mut held = REGION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if held.as_deref() != region {
        *held = region.map(str::to_string);
    }
}

#[cfg(test)]
fn load_region() -> Option<String> {
    REGION.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

/// The window's language from now on.
pub fn set_current(lang: Lang) {
    let _held = hold_language();
    store_current(lang);
}

/// The window's language.
pub fn current() -> Lang {
    let _held = hold_language();
    load_current()
}

fn store_current(lang: Lang) {
    let i = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    CURRENT.store(u8::try_from(i).unwrap_or(0), Ordering::Relaxed);
}

fn load_current() -> Lang {
    Lang::ALL.get(usize::from(CURRENT.load(Ordering::Relaxed))).copied().unwrap_or_default()
}

/// In tests the language is one value for the whole process. A test that changes it holds this
/// lock for the whole change, so a test running alongside waits instead of reading the other
/// language, and the previous language is put back when the guard goes, including when an
/// assertion fails.
#[cfg(test)]
pub(crate) struct RestoreLanguage {
    previous: Lang,
    region: Option<String>,
    _hold: LanguageHold,
}

#[cfg(test)]
impl RestoreLanguage {
    pub(crate) fn hold() -> Self {
        let hold = LanguageHold::acquire();
        Self { previous: load_current(), region: load_region(), _hold: hold }
    }
}

#[cfg(test)]
impl Drop for RestoreLanguage {
    fn drop(&mut self) {
        store_current(self.previous);
        store_region(self.region.as_deref());
    }
}

#[cfg(test)]
std::thread_local! {
    static LANGUAGE_HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
struct LanguageHold {
    /// Held for the whole change. Read nowhere: the lock is the point.
    _guard: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl LanguageHold {
    fn acquire() -> Self {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        LANGUAGE_HELD.with(|held| held.set(true));
        Self { _guard: guard }
    }
}

#[cfg(test)]
impl Drop for LanguageHold {
    fn drop(&mut self) {
        LANGUAGE_HELD.with(|held| held.set(false));
    }
}

#[cfg(test)]
fn hold_language() -> Option<LanguageHold> {
    if LANGUAGE_HELD.with(|held| held.get()) { None } else { Some(LanguageHold::acquire()) }
}

#[cfg(not(test))]
struct LanguageHold;

#[cfg(not(test))]
fn hold_language() -> LanguageHold {
    LanguageHold
}

/// `s` in the interface language.
pub fn t(s: &str) -> &str {
    // //// Neoffice — under the product's name a host gives, when it gives one (`set_product_name`).
    renamed(current().t(s))
}

/// `s` in `context` (`msgctxt`), in the interface language.
pub fn tc<'a>(context: &str, s: &'a str) -> &'a str {
    // //// Neoffice — as above.
    renamed(current().tc(context, s))
}

// //// Neoffice — `t` in a language that is given, so that what reads the engine's and a JMAP run's sentences back (`run_words`) can be
// asked for any language without changing the window's.
/// `s` in `lang`, under the product's name a host gives.
pub fn t_in(lang: Lang, s: &str) -> &str {
    renamed(lang.t(s))
}

/// The form for a count of `n` of `one` / `other` (English singular and plural), in the interface
/// language, with `{n}` filled in (other placeholders are left to [`fmt`]).
pub fn tn(n: u64, one: &str, other: &str) -> String {
    // //// Neoffice — under the product's name a host gives (`set_product_name`).
    fmt(renamed(current().tn(n, one, other)), &[("n", &n.to_string())])
}

/// A number of things, for [`tn`]: any integer (a negative one counts as none).
pub trait Count {
    fn count(self) -> u64;
}

macro_rules! count {
    ($($t:ty),*) => {$(
        impl Count for $t {
            fn count(self) -> u64 {
                u64::try_from(self).unwrap_or(0)
            }
        }
    )*};
}
count!(u8, u16, u32, u64, usize, i32, i64, isize);

/// What didn't happen and then why, as one sentence: `heading` ("Your automatic replies weren't
/// changed") and `reason` ("you are working offline.") are each translated by themselves, so a
/// heading is written once for all its reasons (#912), and the pattern that joins them is
/// translated too, so a language puts its own spacing and punctuation between them (French
/// `{heading} : {reason}`). Its context is what a translator sees beside it.
pub fn with_reason(heading: &str, reason: &str) -> String {
    fmt(crate::tlc!("what didn't happen, then why", "{heading}: {reason}"), &[("heading", heading), ("reason", reason)])
}

/// A command's location (`Home › Respond`) in the interface language, part by part.
pub fn location(loc: &str) -> String {
    mailcraft_i18n::location(current(), loc)
}

// //// Neoffice — the name a host gives the program (a page that frames the browser build names it its own way: NeoMail).
/// The name the program is written with in its interface text.
pub const PRODUCT: &str = "MailCraft";

// //// Neoffice — as above.
/// Show the program under `name` wherever its interface text names it ([`PRODUCT`]): a host that frames the program and
/// gives it its own name calls this once, before the first frame. An empty name, or one longer than 40 characters, puts
/// the program's own back.
pub fn set_product_name(name: &str) {
    let name = name.trim();
    let name = (!name.is_empty() && name.chars().count() <= 40 && !name.chars().any(char::is_control)).then(|| name.to_string());
    product::set(name);
}

// //// Neoffice — as above.
/// `s` with the program's name a host gave, interned so that it can be handed out like a catalogue's entry.
fn renamed(s: &str) -> &str {
    if !s.contains(PRODUCT) {
        return s;
    }
    product::renamed(s).unwrap_or(s)
}

// //// Neoffice — `renamed` for a sentence translated elsewhere: since v0.13.0 the engine's own catalogues translate its
// //// Neoffice — refusals (`CmdError::in_lang`), which never pass through `t`, and the host's name must show there too.
/// `s` under the program's name a host gave, when it gave one.
pub(crate) fn with_product_name(s: String) -> String {
    let named = renamed(&s);
    if named == s {
        return s;
    }
    named.to_string()
}

// //// Neoffice — the product's name and the strings written with it, one per process (one per thread in tests, as `state`).
mod product {
    use std::collections::HashMap;

    #[cfg(not(test))]
    use std::sync::{Mutex, OnceLock};

    #[cfg(not(test))]
    static NAME: OnceLock<Mutex<(Option<String>, HashMap<String, &'static str>)>> = OnceLock::new();

    #[cfg(not(test))]
    fn with<R>(f: impl FnOnce(&mut (Option<String>, HashMap<String, &'static str>)) -> R) -> R {
        let mut guard = NAME.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }

    #[cfg(test)]
    thread_local! {
        static NAME: std::cell::RefCell<(Option<String>, HashMap<String, &'static str>)> = Default::default();
    }

    #[cfg(test)]
    fn with<R>(f: impl FnOnce(&mut (Option<String>, HashMap<String, &'static str>)) -> R) -> R {
        NAME.with_borrow_mut(f)
    }

    pub fn set(name: Option<String>) {
        with(|(current, done)| {
            if *current != name {
                *current = name;
                done.clear();
            }
        });
    }

    /// `s` written with the host's name, when it gave one. The interface's strings are few and fixed, so each form is
    /// made once (as the pseudo-language's are).
    pub fn renamed(s: &str) -> Option<&'static str> {
        with(|(current, done)| {
            let name = current.as_deref()?;
            if let Some(form) = done.get(s) {
                return Some(*form);
            }
            let form: &'static str = Box::leak(s.replace(super::PRODUCT, name).into_boxed_str());
            done.insert(s.to_string(), form);
            Some(form)
        })
    }
}

/// A category's name as shown: the six a new mailbox starts with are kept in English in the
/// file (rules and servers match on the name), and read in the interface language here; any
/// other name is the owner's own and stays as it is.
pub fn category_label(name: &str) -> String {
    match name {
        "Red category" => tl!("Red category"),
        "Orange category" => tl!("Orange category"),
        "Yellow category" => tl!("Yellow category"),
        "Green category" => tl!("Green category"),
        "Blue category" => tl!("Blue category"),
        "Purple category" => tl!("Purple category"),
        other => return other.to_string(),
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_by_default() {
        // (The window's language is shared by the tests running alongside: only English here.)
        assert_eq!(t("Reply"), "Reply");
        assert_eq!(tn(1, "{n} message", "{n} messages"), "1 message");
        assert_eq!(tn(3, "{n} message", "{n} messages"), "3 messages");
        assert_eq!(location("Home › Respond"), "Home › Respond");
    }

    // //// Neoffice — the name a host gives the program, in every language's text, the plurals' included.
    #[test]
    fn a_hosts_name_for_the_program_is_the_one_its_text_shows_in_every_language() {
        assert_eq!(t("About MailCraft"), "About MailCraft", "its own name until a host gives one");
        set_product_name("NeoMail");
        assert_eq!(t("About MailCraft"), "About NeoMail");
        assert_eq!(t_in(Lang::English, "About MailCraft"), "About NeoMail");
        assert_eq!(tn(2, "MailCraft has {n} window", "MailCraft has {n} windows"), "NeoMail has 2 windows");
        // A sentence the engine translated itself (a refusal) and the message box's title.
        assert_eq!(with_product_name("MailCraft ne déplace que…".into()), "NeoMail ne déplace que…");
        assert_eq!(t(PRODUCT), "NeoMail");
        set_product_name("   ");
        assert_eq!(t("About MailCraft"), "About MailCraft", "an empty name puts its own back");
        assert_eq!(with_product_name("MailCraft ne déplace que…".into()), "MailCraft ne déplace que…");
        set_product_name(&"x".repeat(41));
        assert_eq!(t("About MailCraft"), "About MailCraft", "and so does one too long");
    }
}
