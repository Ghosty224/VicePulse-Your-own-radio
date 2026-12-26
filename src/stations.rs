use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, SystemTime};

use crate::config::{self, Config, Entry, File, MY_RADIO};
use crate::library::Library;
use crate::station::Station;
use crate::timetable::{AdvertPlan, Clock, RATE, now};
use crate::{folder, larp, library, logo, share, vicehook};

pub enum Job {
    Load,
    Save,
    Count(PathBuf),
    Logo(u64),
}

#[derive(Default)]
struct Memory {
    player: String,
    clocks: Vec<(String, i64)>,
}

pub const MAX: usize = 100;
const CONFIG: &str = "vicepulse.ini";
const WAVE_CONFIG: &str = "vicewave.ini";
const LEGACY_CONFIG: &str = "viceradio.ini";
const SONGS: &str = "songs.tsv";
const MEMORY: &str = "memory.tsv";
const PLAYER: &str = "player";
const CLOCK: &str = "clock";
const STOP_CHECK: Duration = Duration::from_millis(200);

static MINE: RwLock<Vec<Arc<Station>>> = RwLock::new(Vec::new());
static FRIENDS: RwLock<Vec<Arc<Station>>> = RwLock::new(Vec::new());
static CONFIG_NOW: RwLock<Option<Arc<Config>>> = RwLock::new(None);
static CONFIG_WRITE: Mutex<()> = Mutex::new(());
static JOBS: OnceLock<Sender<Job>> = OnceLock::new();
static CHANGES: AtomicU32 = AtomicU32::new(1);
static SHARED_CHANGES: AtomicU32 = AtomicU32::new(1);
static WAITING: AtomicU32 = AtomicU32::new(0);
static LOADED: AtomicBool = AtomicBool::new(false);
static COUNTED: Mutex<Option<(PathBuf, usize)>> = Mutex::new(None);

pub fn start() -> Receiver<Job> {
    let (sender, receiver) = channel();
    JOBS.get_or_init(|| sender);
    ask(Job::Load);
    receiver
}

pub fn run(jobs: &Receiver<Job>, stop: &AtomicBool) {
    for folder in [folder::data(), folder::logos()] {
        let _ = std::fs::create_dir_all(folder);
    }
    // Run migration once on the library worker before processing the first load.
    // An existing file is not rewritten if all station keys are already present.
    save_config(|file| write_default(file), false);
    let mut library = Library::load(&folder::data().join(SONGS));
    let mut loudness = crate::loudness::Analyzer::new();
    let mut memory = Memory::load(&folder::data().join(MEMORY));
    while !stop.load(Ordering::SeqCst) {
        let job = match jobs.recv_timeout(STOP_CHECK) {
            Ok(job) => job,
            Err(RecvTimeoutError::Timeout) => {
                loudness.step(&|| stop.load(Ordering::SeqCst) || WAITING.load(Ordering::SeqCst) != 0);
                continue;
            },
            Err(RecvTimeoutError::Disconnected) => break,
        };
        match job {
            Job::Load => {
                load(&mut library, &memory, stop);
                if !stop.load(Ordering::SeqCst) { loudness.refresh(); }
            },
            Job::Save => memory.save(),
            Job::Count(path) => count(path, stop),
            Job::Logo(key) => {
                logo::make_pool(&folder::logos(), key);
            }
        }
        WAITING.fetch_sub(1, Ordering::SeqCst);
    }
    library.save(&folder::data().join(SONGS));
}

pub fn ask(job: Job) {
    if let Some(jobs) = JOBS.get() {
        WAITING.fetch_add(1, Ordering::SeqCst);
        let _ = jobs.send(job);
    }
}

pub fn loaded() -> bool {
    LOADED.load(Ordering::SeqCst)
}

pub fn busy() -> bool {
    WAITING.load(Ordering::SeqCst) != 0
}

pub fn edit(change: impl FnOnce(&mut File)) {
    if write_config(change) {
        ask(Job::Load);
    }
}

pub fn set(name: &str, value: &str) {
    write_config(|file| file.set(name, value));
    changed();
}

fn write_config(change: impl FnOnce(&mut File)) -> bool {
    save_config(change, true)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfigOrigin {
    Current,
    Wave,
    Legacy,
    Missing,
}

// Only use the old name if the new file genuinely does not exist.
// An unreadable or intentionally empty new file must never silently load the old settings.
fn config_text(dir: &Path) -> std::io::Result<(String, ConfigOrigin)> {
    for (name, origin) in [(CONFIG, ConfigOrigin::Current), (WAVE_CONFIG, ConfigOrigin::Wave), (LEGACY_CONFIG, ConfigOrigin::Legacy)] {
        match std::fs::read_to_string(dir.join(name)) {
            Ok(text) => return Ok((text, origin)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    Ok((String::new(), ConfigOrigin::Missing))
}

fn edit_config_at(dir: &Path, change: impl FnOnce(&mut File)) -> std::io::Result<ConfigOrigin> {
    let (original, origin) = config_text(dir)?;
    let mut file = File::new(&original);
    let before = file.text();
    change(&mut file);
    file.ensure_advert_defaults();
    let after = file.text();
    // Migration must create the renamed INI even if its contents already contain
    // every default. Keep the legacy file untouched for rollback.
    if after != before || origin != ConfigOrigin::Current {
        let path = dir.join(CONFIG);
        let part = dir.join("vicepulse.ini.part");
        std::fs::write(&part, after)?;
        std::fs::rename(part, path)?;
    }
    Ok(origin)
}

fn save_config(change: impl FnOnce(&mut File), notify: bool) -> bool {
    let _guard = CONFIG_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = folder::plugin();
    match edit_config_at(&dir, change) {
        Ok(ConfigOrigin::Wave) => vicehook::log("Migrated vicewave.ini to vicepulse.ini; original kept as backup"),
        Ok(ConfigOrigin::Legacy) => vicehook::log("Migrated viceradio.ini to vicepulse.ini; original kept as backup"),
        Ok(_) => {},
        Err(error) => {
            vicehook::log(&format!("cannot read or save {}: {error}", dir.join(CONFIG).display()));
            if notify { vicehook::notify(&format!("VicePulse cannot read or save {CONFIG}")); }
            return false;
        }
    }
    keep_config(read_config().0);
    true
}

pub fn rename(old: &str, new: &str) {
    if let Some(station) = mine().into_iter().find(|station| station.name() == old) {
        station.state().name = new.to_string();
    }
    edit(|file| {
        write_default(file);
        file.rename(old, new);
    });
    ask(Job::Save);
}

pub fn add(name: &str, folder: &Path) {
    let default_plays = mine().iter().any(|station| config::same(&station.name(), MY_RADIO) && !station.state().songs.is_empty());
    edit(|file| {
        if default_plays {
            write_default(file);
        }
        file.add_station(name, folder);
    });
}

pub fn add_folder(station: &str, folder: &Path) {
    edit(|file| {
        write_default(file);
        file.add_folder(station, folder);
    });
}

pub fn all() -> Vec<Arc<Station>> {
    let friends = FRIENDS.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    mine().into_iter().chain(friends.iter().cloned()).take(MAX).collect()
}

pub fn mine() -> Vec<Arc<Station>> {
    MINE.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

pub fn find(hash: u32) -> Option<Arc<Station>> {
    all().into_iter().find(|station| station.hash == hash)
}

pub fn set_friends(friends: Vec<Arc<Station>>) {
    *FRIENDS.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = friends;
    CHANGES.fetch_add(1, Ordering::SeqCst);
}

pub fn friends() -> Vec<Arc<Station>> {
    FRIENDS.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

pub fn changes() -> u32 {
    CHANGES.load(Ordering::SeqCst)
}

pub fn shared_changes() -> u32 {
    SHARED_CHANGES.load(Ordering::SeqCst)
}

pub fn changed() {
    SHARED_CHANGES.fetch_add(1, Ordering::SeqCst);
    CHANGES.fetch_add(1, Ordering::SeqCst);
}

pub fn skip(station: &Station, direction: i32) {
    if !station.mine {
        return;
    }
    station.skip(direction);
    changed();
    ask(Job::Save);
}

pub fn config() -> Arc<Config> {
    CONFIG_NOW.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone().unwrap_or_default()
}

pub fn counted(folder: &Path) -> Option<usize> {
    let counted = COUNTED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    counted.as_ref().filter(|(known, _)| known == folder).map(|(_, songs)| *songs)
}

pub fn windows_music() -> PathBuf {
    std::env::var("USERPROFILE").map(|home| PathBuf::from(home).join("Music")).unwrap_or_default()
}

fn write_default(file: &mut File) {
    if !file.config().0.has_music() {
        file.add_folder(MY_RADIO, &windows_music());
    }
}

fn count(folder: PathBuf, stop: &AtomicBool) {
    let given_up = || stop.load(Ordering::SeqCst) || WAITING.load(Ordering::SeqCst) > 1;
    let songs = library::scan(std::slice::from_ref(&folder), &given_up).0.len();
    if !given_up() {
        *COUNTED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((folder, songs));
    }
}

fn load(library: &mut Library, memory: &Memory, stop: &AtomicBool) {
    let (config, problems) = read_config();
    for problem in problems {
        vicehook::log(&format!("{CONFIG}: {problem}"));
    }
    if config.stations.len() > MAX {
        vicehook::log(&format!("{CONFIG}: {} stations, only the first {MAX} are used", config.stations.len()));
    }
    keep_config(config.clone());
    let before = mine();
    let entries: Vec<&Entry> = config.stations.iter().take(MAX).collect();
    let mut stations = Vec::new();
    for entry in &entries {
        let station = before.iter().find(|station| station.name() == entry.name).cloned();
        let station = station.unwrap_or_else(|| Arc::new(Station::new(larp::name_hash(&format!("{}{}", memory.player, entry.name)), true, &entry.name)));
        set_logo(&station, entry);
        if station.state().songs.is_empty() {
            let music = library.last_songs(&entry.folders);
            let ads = if entry.adverts { library.last_songs(&entry.advert_folders) } else { Vec::new() };
            set_songs(&station, entry, music, ads, memory);
        }
        stations.push(station);
    }
    keep(stations.clone());
    for (station, entry) in stations.iter().zip(&entries) {
        let songs = library.songs(&entry.folders, stop);
        let ads = if entry.adverts && !songs.is_empty() && !stop.load(Ordering::SeqCst) {
            library.songs(&entry.advert_folders, stop)
        } else { Vec::new() };
        if stop.load(Ordering::SeqCst) {
            return;
        }
        set_songs(station, entry, songs, ads, memory);
    }
    keep(stations);
    library.save(&folder::data().join(SONGS));
}

fn set_logo(station: &Station, entry: &Entry) {
    let logo = logo::prepare(entry.logo.as_deref(), &folder::logos());
    if let Some(key) = logo {
        if logo::make_pool(&folder::logos(), key).is_none() {
            vicehook::log(&format!("VISE_COMPAT: logo pool generation failed for {} ({key:016x})", entry.name));
        }
    } else {
        vicehook::log(&format!("VISE_COMPAT: logo preparation failed for {}", entry.name));
    }
    station.state().logo = logo;
}

fn set_songs(station: &Station, entry: &Entry, mut songs: Vec<library::Song>, mut ads: Vec<library::Song>, memory: &Memory) {
    // An advert directory should be separate from every music directory. Exclude
    // overlapping paths from the music list so ads never play as shuffled songs.
    let ad_paths: std::collections::HashSet<_> = ads.iter().map(|a| a.path.clone()).collect();
    songs.retain(|s| !ad_paths.contains(&s.path) && !entry.advert_folders.iter().any(|f| s.path.starts_with(f)));
    ads.retain(|a| a.length > 0);
    ads.sort_by(|a, b| a.path.cmp(&b.path));
    ads.dedup_by(|a, b| a.path == b.path);
    // Keep the generated schedule bounded, especially for tiny music libraries.
    ads.truncate(256);
    let music_count = songs.len();
    let plan = if entry.adverts && music_count != 0 && !ads.is_empty() {
        let every = if entry.advert_every_songs == 0 { 3 } else { entry.advert_every_songs };
        let per_break = if entry.adverts_per_break == 0 { 2 } else { entry.adverts_per_break };
        vicehook::log(&format!("commercial breaks: {}: {} ads, about every {} songs (up to {} ads)", entry.name, ads.len(), every, per_break));
        for ad in &mut ads { crate::library::label_commercial(ad); }
        songs.extend(ads);
        Some(AdvertPlan { music: music_count, every, per_break })
    } else {
        if entry.adverts { vicehook::log(&format!("commercial breaks: {}: no usable adverts or music; skipping breaks", entry.name)); }
        None
    };
    let mut state = station.state();
    if *state.songs == songs && state.advert_plan == plan {
        return;
    }
    vicehook::log(&format!("\"{}\": {} songs in {} folders", entry.name, songs.len(), entry.folders.len()));
    state.pack = Arc::new(share::pack(&songs));
    let clock = if state.songs.is_empty() { memory.clock(&entry.name) } else { state.clock() };
    state.set_programme(songs, u64::from(station.hash), clock, plan);
}

fn keep(stations: Vec<Arc<Station>>) {
    *MINE.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = stations;
    LOADED.store(true, Ordering::SeqCst);
    changed();
}

fn keep_config(config: Config) {
    *CONFIG_NOW.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Arc::new(config));
}

fn read_config() -> (Config, Vec<String>) {
    let text = match config_text(&folder::plugin()) {
        Ok((text, _)) => text,
        Err(error) => {
            vicehook::log(&format!("cannot read {CONFIG}: {error}"));
            String::new()
        }
    };
    let (mut config, problems) = File::new(&text).config();
    if !config.has_music() {
        config.play(windows_music());
    }
    (config, problems)
}

impl Memory {
    fn load(file: &Path) -> Memory {
        let mut memory = Memory::default();
        for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
            match line.split('\t').collect::<Vec<_>>()[..] {
                [PLAYER, player] => memory.player = player.to_string(),
                [CLOCK, ahead, name] => memory.clocks.extend(ahead.parse().map(|ahead| (name.to_string(), ahead))),
                _ => {}
            }
        }
        if memory.player.is_empty() {
            let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
            memory.player = format!("{:016x}", logo::hash(format!("{time}{}", std::process::id()).as_bytes()));
            memory.write();
        }
        memory
    }

    fn save(&mut self) {
        for station in mine() {
            let state = station.state();
            let ahead = state.clock().ahead;
            self.clocks.retain(|(name, _)| *name != state.name);
            if ahead != 0 {
                self.clocks.push((state.name.clone(), ahead));
            }
        }
        self.write();
    }

    fn write(&self) {
        let clocks = self.clocks.iter().map(|(name, ahead)| format!("{CLOCK}\t{ahead}\t{name}\n"));
        let text: String = std::iter::once(format!("{PLAYER}\t{}\n", self.player)).chain(clocks).collect();
        let _ = std::fs::write(folder::data().join(MEMORY), text);
    }

    fn clock(&self, name: &str) -> Clock {
        let ahead = self.clocks.iter().find(|(known, _)| known == name).map_or(0, |(_, ahead)| *ahead);
        Clock { ahead, before: ahead, since: now().saturating_sub(RATE) }
    }
}

#[cfg(test)]
mod config_rename_tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("vicepulse-config-{}-{now}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    const OLD: &str = "; My custom station\r\nvolume = -4\r\n[Personal FM]\r\nfolder = F:\\Music\r\nlogo = F:\\Personal.png\r\nadverts = yes\r\nadvert_folder = F:\\Ads\r\nadvert_every_songs = 5\r\nadverts_per_break = 2\r\n";

    #[test]
    fn rename_preserves_existing_station_settings_and_backup() {
        let fixture = Fixture::new();
        let legacy = fixture.0.join(LEGACY_CONFIG);
        std::fs::write(&legacy, OLD).unwrap();
        // Fully populated configs migrate even when there are no changes to make.
        assert_eq!(edit_config_at(&fixture.0, |_| {}).unwrap(), ConfigOrigin::Legacy);
        let (text, origin) = config_text(&fixture.0).unwrap();
        assert_eq!(origin, ConfigOrigin::Current);
        assert_eq!(File::new(&text).config(), File::new(OLD).config());
        assert!(text.contains("; My custom station"));
        assert_eq!(std::fs::read_to_string(&legacy).unwrap(), OLD);
        edit_config_at(&fixture.0, |file| file.set("volume", "-8")).unwrap();
        assert_eq!(File::new(&config_text(&fixture.0).unwrap().0).config().0.volume, -8.0);
        assert_eq!(std::fs::read_to_string(legacy).unwrap(), OLD);
    }

    #[test]
    fn wave_migrates_first_and_keeps_both_old_files() {
        let fixture = Fixture::new();
        let wave = fixture.0.join(WAVE_CONFIG);
        let radio = fixture.0.join(LEGACY_CONFIG);
        std::fs::write(&wave, OLD).unwrap();
        std::fs::write(&radio, "volume = -12\n").unwrap();
        assert_eq!(edit_config_at(&fixture.0, |_| {}).unwrap(), ConfigOrigin::Wave);
        assert_eq!(File::new(&config_text(&fixture.0).unwrap().0).config(), File::new(OLD).config());
        assert_eq!(std::fs::read_to_string(wave).unwrap(), OLD);
        assert_eq!(std::fs::read_to_string(radio).unwrap(), "volume = -12\n");
    }

    #[test]
    fn unreadable_wave_does_not_silently_fall_back() {
        let fixture = Fixture::new();
        std::fs::write(fixture.0.join(WAVE_CONFIG), [0xff, 0xfe]).unwrap();
        std::fs::write(fixture.0.join(LEGACY_CONFIG), OLD).unwrap();
        assert!(edit_config_at(&fixture.0, |_| {}).is_err());
        assert!(!fixture.0.join(CONFIG).exists());
    }

    #[test]
    fn new_config_takes_priority_and_is_not_replaced_by_legacy() {
        let fixture = Fixture::new();
        std::fs::write(fixture.0.join(LEGACY_CONFIG), OLD).unwrap();
        std::fs::write(fixture.0.join(WAVE_CONFIG), "volume = -6\n").unwrap();
        std::fs::write(fixture.0.join(CONFIG), "volume = -12\n").unwrap();
        assert_eq!(edit_config_at(&fixture.0, |_| {}).unwrap(), ConfigOrigin::Current);
        assert_eq!(File::new(&config_text(&fixture.0).unwrap().0).config().0.volume, -12.0);
        std::fs::write(fixture.0.join(CONFIG), "").unwrap();
        assert_eq!(config_text(&fixture.0).unwrap(), (String::new(), ConfigOrigin::Current));
    }

    #[test]
    fn fresh_install_creates_only_vicepulse_ini() {
        let fixture = Fixture::new();
        assert_eq!(edit_config_at(&fixture.0, |file| file.add_folder(MY_RADIO, Path::new("Music"))).unwrap(), ConfigOrigin::Missing);
        assert!(fixture.0.join(CONFIG).is_file());
        assert!(!fixture.0.join(LEGACY_CONFIG).exists());
        assert!(!fixture.0.join(WAVE_CONFIG).exists());
    }

    #[test]
    fn invalid_new_config_does_not_overwrite_or_use_legacy() {
        let fixture = Fixture::new();
        std::fs::write(fixture.0.join(LEGACY_CONFIG), OLD).unwrap();
        std::fs::write(fixture.0.join(CONFIG), [0xff, 0xfe]).unwrap();
        assert!(edit_config_at(&fixture.0, |_| {}).is_err());
        assert_eq!(std::fs::read(fixture.0.join(CONFIG)).unwrap(), [0xff, 0xfe]);
    }
}
