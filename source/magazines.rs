//! KnotStar Magazines: every magazine in the game turns into an issue of Femboys and Firearms.
//! It hands the game our pictures when the game loads its own magazine textures. No game file changes, and with the mod gone the old ones are back.
//! No crates needed:  rustc --edition 2021 --crate-type cdylib -C opt-level=2 -C target-feature=+crt-static magazines.rs -o knotstar-magazines.asi
//!
//! Next to the .asi there's a folder "knotstar-magazines" with:
//!   swaps.txt              one texture a line: <store> <key, 16 hex digits> <layout>
//!   pictures/<layout>/*.png  the covers, already at that texture's size (make.py makes them)
//! Every start deals the covers out again. It remembers how often each one has been on a magazine (seen.txt), and the ones you've seen least go
//! first, so all of them get their turn. Delete seen.txt to start over. What it did ends up in knotstar-magazines/log.txt.
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CString, OsString};
use std::fmt::Write as _;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

#[cfg(test)]
unsafe fn textureReplace(_: *const c_char, _: u64, _: *const c_char) -> c_int { 0 }       // the tests run without ViceHook
#[cfg(not(test))]
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn textureReplace(store: *const c_char, key: u64, png: *const c_char) -> c_int;
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, address: *const c_void, module: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
}

/// The folder this plugin is in.
fn home() -> Option<PathBuf> {
    let mut module = std::ptr::null_mut();
    let mut name = [0u16; 2048];
    // 4: the address is one inside the module, 2: don't count this as a use of it
    let n = unsafe {
        if GetModuleHandleExW(4 | 2, home as *const c_void, &mut module) == 0 { return None; }
        GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32)
    } as usize;
    if n == 0 || n >= name.len() { return None; }
    PathBuf::from(OsString::from_wide(&name[..n])).parent().map(|p| p.join("knotstar-magazines"))
}

struct Swap { store: String, key: u64, layout: String }

fn read_swaps(text: &str) -> Vec<Swap> {
    text.lines().filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { return None; }
        let mut parts = line.split_whitespace();
        let (store, key, layout) = (parts.next()?, parts.next()?, parts.next()?);
        Some(Swap { store: store.to_string(), key: u64::from_str_radix(key, 16).ok()?, layout: layout.to_string() })
    }).collect()
}

fn pictures(folder: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x.eq_ignore_ascii_case("png"))).collect();
    list.sort();
    list
}

/// The next number, somewhere from 0 up to `below`.
fn random(seed: &mut u64, below: usize) -> usize {
    *seed ^= *seed << 13; *seed ^= *seed >> 7; *seed ^= *seed << 17;
    (*seed % below.max(1) as u64) as usize
}

type Seen = HashMap<String, u32>;

/// seen.txt: a cover and how often it has been on a magazine, one a line.
fn read_seen(text: &str) -> Seen {
    text.lines().filter_map(|l| { let (n, c) = l.trim().rsplit_once(' ')?; Some((n.to_string(), c.parse().ok()?)) }).collect()
}
fn write_seen(seen: &Seen) -> String {
    let mut lines: Vec<String> = seen.iter().map(|(n, c)| format!("{n} {c}\n")).collect();
    lines.sort();
    lines.concat()
}

fn cover(picture: &Path) -> String { picture.file_stem().unwrap_or_default().to_string_lossy().into_owned() }

/// Which picture comes next: one that isn't on a magazine yet this start, then one you've seen the least, any of them if there are several.
/// Without the first rule a start that uses up the last fresh covers could deal one of them twice.
fn next(pictures: &[PathBuf], seen: &Seen, dealt: &Seen, seed: &mut u64) -> Option<usize> {
    let count = |list: &Seen, p: &PathBuf| list.get(&cover(p)).copied().unwrap_or(0);
    let times = |p: &PathBuf| (count(dealt, p), count(seen, p));
    let least = pictures.iter().map(times).min()?;
    let fresh: Vec<usize> = (0..pictures.len()).filter(|&i| times(&pictures[i]) == least).collect();
    Some(fresh[random(seed, fresh.len())])
}

fn swap_all() {
    let Some(home) = home() else { return };
    let mut log = String::new();
    let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
    let mut swaps = match std::fs::read_to_string(home.join("swaps.txt")) { Ok(t) => read_swaps(&t), Err(e) => { let _ = std::fs::write(home.join("log.txt"), format!("no swaps.txt: {e}\n")); return } };
    let mut seen = std::fs::read_to_string(home.join("seen.txt")).map(|t| read_seen(&t)).unwrap_or_default();
    let mut folders: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for s in &swaps { folders.entry(s.layout.clone()).or_insert_with(|| pictures(&home.join("pictures").join(&s.layout))); }
    // The odd magazines only have a few covers to pick from, so they choose first and the common one takes what's left.
    swaps.sort_by_key(|s| folders[&s.layout].len());
    let (mut good, mut dealt) = (0, Seen::new());
    for s in &swaps {
        let list = &folders[&s.layout];
        let Some(i) = next(list, &seen, &dealt, &mut seed) else { let _ = writeln!(log, "no pictures in pictures/{}", s.layout); continue };
        let (Ok(store), Ok(png)) = (CString::new(s.store.as_str()), CString::new(list[i].to_string_lossy().as_ref())) else { continue };
        let id = unsafe { textureReplace(store.as_ptr(), s.key, png.as_ptr()) };
        if id != 0 { good += 1; *dealt.entry(cover(&list[i])).or_insert(0) += 1; *seen.entry(cover(&list[i])).or_insert(0) += 1; let _ = std::fs::write(home.join("seen.txt"), write_seen(&seen)); }
        let _ = writeln!(log, "{} {:016x} {} {}", if id != 0 { "ok" } else { "FAILED" }, s.key, s.layout, cover(&list[i]));
        let _ = std::fs::write(home.join("log.txt"), format!("{good} of {} done, {} covers seen so far\n{log}", swaps.len(), seen.len()));
    }
}

/// ViceHook calls this once the plugin is loaded. Each picture takes about a second, so it happens on a thread of its own.
#[no_mangle]
pub extern "C" fn ViceHookOnLoad() {
    std::thread::spawn(|| { let _ = std::panic::catch_unwind(swap_all); });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swaps_are_read() {
        let s = read_swaps("# a note\n\ndata/ttdb/props/a.ttpf 70fdc96dc6b44b63 cover\nbroken line\nx nothex y\n");
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].key, s[0].layout.as_str()), (0x70fdc96dc6b44b63, "cover"));
    }
    #[test]
    fn every_cover_gets_its_turn() {
        let all: Vec<PathBuf> = (1..=128).map(|n| PathBuf::from(format!("pictures/cover/{n:03}.png"))).collect();
        let (mut seen, mut seed) = (Seen::new(), 12345u64);
        for start in 1..=9 {
            let (mut now, mut dealt) = (Vec::new(), Seen::new());
            for _ in 0..43 { let i = next(&all, &seen, &dealt, &mut seed).unwrap(); *dealt.entry(cover(&all[i])).or_insert(0) += 1; *seen.entry(cover(&all[i])).or_insert(0) += 1; now.push(i); }
            now.sort(); now.dedup();
            assert_eq!(now.len(), 43, "no cover twice in one start");
            seen = read_seen(&write_seen(&seen)); // the way the next start gets it
            assert_eq!(seen.len(), (43 * start).min(128));
        }
    }
    #[test]
    fn few_covers_are_shared_out_evenly() {
        let few: Vec<PathBuf> = (1..=9).map(|n| PathBuf::from(format!("{n:03}.png"))).collect();
        let (seen, mut dealt, mut seed) = (Seen::new(), Seen::new(), 99u64);
        for _ in 0..43 { let i = next(&few, &seen, &dealt, &mut seed).unwrap(); *dealt.entry(cover(&few[i])).or_insert(0) += 1; }
        assert!(dealt.len() == 9 && dealt.values().all(|&n| n == 4 || n == 5));
    }
    #[test]
    fn a_broken_seen_file_or_an_empty_folder_is_fine() {
        assert_eq!(read_seen("001 2\nnonsense\n002 x\n\n003 0\n").len(), 2);
        assert!(next(&[], &Seen::new(), &Seen::new(), &mut 7).is_none());
    }
}
