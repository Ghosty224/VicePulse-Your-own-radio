use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::canvas::{Align, Canvas, HEIGHT, fit, fit_end, width};
use crate::config::{self, Config};
use crate::keys::{self, Keyboard};
use crate::library::Song;
use crate::picker::{Kind, Picker};
use crate::station::Station;
use crate::stations;
use crate::timetable::{RATE, now};
use crate::{folder, larp, logo, vicehook};

#[derive(Default)]
pub struct Menu {
    open: bool,
    closed_at: Option<Instant>,
    in_details: bool,
    item: usize,
    row: usize,
    first_item: usize,
    first_row: usize,
    section: usize,
    pad: bool,
    confirming: bool,
    page: Page,
    notice: Option<(String, Instant)>,
    view: View,
    images: HashMap<PathBuf, Option<i32>>,
    last_folder: Option<PathBuf>,
}

#[derive(Default)]
enum Page {
    #[default]
    Details,
    Name {
        of: Option<String>,
        text: String,
    },
    Key(&'static str),
    Pick {
        target: Target,
        picker: Picker,
    },
}

enum Target {
    NewStation(String),
    Folder(String),
    AdvertFolder(String),
    Logo(String),
}

#[derive(Default)]
struct View {
    built: Option<Instant>,
    items: Vec<Item>,
    rows: Vec<Row>,
}

struct Item {
    kind: ItemKind,
    title: String,
    detail: String,
    logo: Option<u64>,
    songs: String,
    progress: Option<f32>,
    commercial: bool,
}

#[derive(Clone)]
enum ItemKind {
    Mine(String, Option<Arc<Station>>),
    Friend(Arc<Station>),
    Add,
    Settings,
}

struct Row {
    action: Action,
    label: String,
    value: String,
}

#[derive(Clone, PartialEq)]
enum Action {
    Section,
    TuneIn,
    Skip,
    Rename,
    Logo,
    RemoveFolder(PathBuf),
    AddFolder,
    Adverts,
    AdvertEvery,
    AdvertsPerBreak,
    AddAdvertFolder,
    RemoveAdvertFolder(PathBuf),
    RemoveStation,
    AddStation,
    Volume,
    Normalize,
    TargetLufs,
    MaxGain,
    Share,
    Key(&'static str),
}

const REFRESH: Duration = Duration::from_millis(250);
const NOTICE: Duration = Duration::from_secs(4);
const RELEASE: Duration = Duration::from_secs(1);
const VOLUME_STEP: f32 = 1.0;

const WIDTH: f32 = 1510.0;
const SIDE: f32 = 35.0;
const TOP: f32 = 74.0;
const HEAD: f32 = 86.0;
const RULE: f32 = 3.0;
const FOOT: f32 = 70.0;
const LIST: f32 = 0.31;
const PAD: f32 = 24.0;
const ITEM: f32 = 67.0;
const ITEM_LOGO: f32 = 48.0;
const ROW: f32 = 54.0;
const LOGO: f32 = 126.0;
const TITLE: f32 = 96.0;
const TABS: f32 = 58.0;
const HERO: f32 = 178.0;
const BIG: f32 = 32.0;
const NORMAL: f32 = 22.0;
const SMALL: f32 = 17.0;

const BACKDROP: u32 = 0x0808_11A6;
const PANEL: u32 = 0x1517_25F5;
const SIDEBAR: u32 = 0x1011_1DFB;
const CARD: u32 = 0x2225_35FF;
const HEADER: u32 = 0x1A1B_2BFF;
const FOOTER: u32 = 0x0F10_1BFF;
const TEXT: u32 = 0xFFF6_EAFF;
const DIM: u32 = 0xB8BE_CEFF;
const ACCENT: u32 = 0xFF88_AAFF;
const AQUA: u32 = 0x64E9_D6FF;
const SELECTED: u32 = 0x4930_46FF;
const HELD: u32 = 0x272A_3BFF;
const LINE: u32 = 0xFFFFFF16;
const EMPTY: u32 = 0x332C_48FF;
const KEYCAP: u32 = 0x3236_48FF;
const DARK_TEXT: u32 = 0x1915_25FF;
const RULE_COLORS: [u32; 3] = [0xFFBD_83FF, 0xFF75_A5FF, 0x59DF_D3FF];

fn sections(kind: &ItemKind) -> &'static [&'static str] {
    match kind {
        ItemKind::Mine(..) => &["Playback", "Library", "Commercials"],
        ItemKind::Settings => &["Audio", "Controls"],
        _ => &[],
    }
}

fn change_section(section: usize, count: usize, by: isize) -> usize {
    if count == 0 { return 0; }
    (section as isize + by).rem_euclid(count as isize) as usize
}

fn action_section(action: &Action) -> usize {
    match action {
        Action::Rename | Action::Logo | Action::RemoveFolder(_) | Action::AddFolder | Action::RemoveStation => 1,
        Action::Adverts | Action::AdvertEvery | Action::AdvertsPerBreak | Action::AddAdvertFolder | Action::RemoveAdvertFolder(_) => 2,
        Action::Share | Action::Key(_) => 1,
        _ => 0,
    }
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn update(&mut self, keyboard: &Keyboard) {
        self.pad = keyboard.using_pad();
        let config = stations::config();
        let toggled = keyboard.pressed().contains(&config.menu) && vicehook::can_draw();
        if !self.open && !toggled {
            self.release(keyboard);
            return;
        }
        if !self.open {
            self.open = true;
            self.page = Page::Details;
            self.view.built = None;
        } else if toggled && matches!(self.page, Page::Details) {
            self.close();
        } else {
            self.press_all(keyboard, &config);
        }
        vicehook::keep_input_from_game();
        if !self.open {
            return;
        }
        if self.view.built.is_none_or(|at| at.elapsed() >= REFRESH) {
            self.rebuild();
        }
        self.draw(&Canvas::of_window());
    }

    fn release(&mut self, keyboard: &Keyboard) {
        if self.closed_at.is_some_and(|at| keyboard.any_down() && at.elapsed() < RELEASE) {
            vicehook::keep_input_from_game();
            return;
        }
        self.closed_at = None;
    }

    fn close(&mut self) {
        self.open = false;
        self.closed_at = Some(Instant::now());
    }

    fn press_all(&mut self, keyboard: &Keyboard, config: &Config) {
        if let Page::Name { text, .. } = &mut self.page {
            let typed = keyboard.typed();
            let letters = typed.chars().filter(|letter| !letter.is_control() && !"[]".contains(*letter));
            let room = config::NAME_MAX.saturating_sub(text.chars().count());
            text.extend(letters.take(room));
        }
        for key in keyboard.pressed() {
            self.press(*key, config);
            self.rebuild();
        }
    }

    fn press(&mut self, key: u32, config: &Config) {
        match std::mem::take(&mut self.page) {
            Page::Details => self.press_in_details(key, config),
            Page::Name { of, text } => self.press_in_name(key, of, text, config),
            Page::Key(setting) => self.press_for_key(key, setting, config),
            Page::Pick { target, picker } => self.press_in_picker(key, target, picker),
        }
    }

    fn press_in_details(&mut self, key: u32, config: &Config) {
        let action = self.view.rows.get(self.row).map(|row| row.action.clone()).filter(|_| self.in_details);
        let confirming = std::mem::take(&mut self.confirming);
        match key {
            keys::UP => self.step(-1),
            keys::DOWN => self.step(1),
            keys::PAGE_UP => self.step(-5),
            keys::PAGE_DOWN => self.step(5),
            keys::LEFT if action == Some(Action::Section) => self.switch_section(-1),
            keys::RIGHT if action == Some(Action::Section) => self.switch_section(1),
            keys::LEFT if action == Some(Action::Volume) => change_volume(config, -VOLUME_STEP),
            keys::RIGHT if action == Some(Action::Volume) => change_volume(config, VOLUME_STEP),
            keys::LEFT if action == Some(Action::TargetLufs) => change_target(config, -1.0),
            keys::RIGHT if action == Some(Action::TargetLufs) => change_target(config, 1.0),
            keys::LEFT if action == Some(Action::MaxGain) => change_max_gain(config, -1.0),
            keys::RIGHT if action == Some(Action::MaxGain) => change_max_gain(config, 1.0),
            keys::LEFT if matches!(action, Some(Action::AdvertEvery | Action::AdvertsPerBreak)) => {
                if let Some(action) = action { self.change_adverts(action, -1); }
            }
            keys::RIGHT if matches!(action, Some(Action::AdvertEvery | Action::AdvertsPerBreak)) => {
                if let Some(action) = action { self.change_adverts(action, 1); }
            }
            keys::RIGHT => self.in_details = !self.view.rows.is_empty(),
            keys::LEFT => self.in_details = false,
            keys::ESCAPE if self.in_details => self.in_details = false,
            keys::ESCAPE => self.close(),
            keys::ENTER => match action {
                Some(action) => self.act(action, confirming, config),
                None if matches!(self.kind(), Some(ItemKind::Add)) => self.act(Action::AddStation, false, config),
                None => self.in_details = !self.view.rows.is_empty(),
            },
            _ => {}
        }
    }

    fn switch_section(&mut self, by: isize) {
        let count = self.kind().map_or(0, |kind| sections(kind).len());
        self.section = change_section(self.section, count, by);
        self.row = 0;
        self.first_row = 0;
    }

    fn change_adverts(&mut self, action: Action, by: isize) {
        let Some(ItemKind::Mine(name, _)) = self.kind().cloned() else { return; };
        let config = stations::config();
        let Some(entry) = config.stations.iter().find(|entry| entry.name == name) else { return; };
        let (key, current, max) = match action {
            Action::AdvertEvery => ("advert_every_songs", entry.advert_every_songs, 20),
            Action::AdvertsPerBreak => ("adverts_per_break", entry.adverts_per_break, 4),
            _ => return,
        };
        let next = current.saturating_add_signed(by).clamp(1, max);
        if next != current {
            stations::edit(|file| file.set_station_advert(&name, key, &next.to_string()));
        }
    }
    fn press_in_name(&mut self, key: u32, of: Option<String>, mut text: String, config: &Config) {
        match key {
            keys::ESCAPE => return,
            keys::BACKSPACE => {
                text.pop();
            }
            keys::ENTER => {
                let name = config::clean_name(&text);
                let taken = config.stations.iter().any(|station| config::same(&station.name, &name) && of.as_ref() != Some(&station.name));
                if !name.is_empty() && !taken {
                    self.name(of, name);
                    return;
                }
                self.tell(if taken { "You already have a station with this name" } else { "Type a name first" });
            }
            _ => {}
        }
        self.page = Page::Name { of, text };
    }

    fn name(&mut self, of: Option<String>, name: String) {
        match of {
            Some(old) if old == name => {}
            Some(old) => stations::rename(&old, &name),
            None => self.pick(Kind::Folder, Target::NewStation(name)),
        }
    }

    fn press_for_key(&mut self, key: u32, setting: &'static str, config: &Config) {
        if key == keys::ESCAPE {
            return;
        }
        let taken = [("next", config.next), ("back", config.back), ("menu", config.menu)].iter().any(|(other, code)| *other != setting && *code == key);
        let Some(name) = keys::name(key).filter(|_| !taken) else {
            self.tell(if taken { "This key is already used here" } else { "Use F1 to F12, Home, End, Insert, Delete, Pause or Page Up/Down" });
            self.page = Page::Key(setting);
            return;
        };
        stations::set(setting, name);
    }

    fn press_in_picker(&mut self, key: u32, target: Target, mut picker: Picker) {
        let mut picked = None;
        match key {
            keys::UP => picker.step(-1),
            keys::DOWN => picker.step(1),
            keys::ENTER | keys::RIGHT => picked = picker.enter(key == keys::ENTER),
            keys::LEFT | keys::ESCAPE if !picker.leave() => return,
            _ => {}
        }
        match picked {
            Some(picked) => self.use_picked(target, &picked),
            None => self.page = Page::Pick { target, picker },
        }
    }

    fn use_picked(&mut self, target: Target, picked: &Path) {
        self.last_folder = picked.parent().map(PathBuf::from).or(self.last_folder.take());
        match target {
            Target::NewStation(name) => {
                stations::add(&name, picked);
                self.view.items.clear(); // keep the newly added index on rebuild
                self.item = stations::config().stations.len().saturating_sub(1);
                self.in_details = false;
                (self.section, self.row, self.first_row) = (0, 0, 0);
                self.tell(&format!("{name} joins the radio once its songs are read"));
            }
            Target::Folder(station) => {
                if stations::config().stations.iter().any(|entry| entry.name == station && entry.folders.iter().any(|folder| folder == picked)) {
                    self.tell("This folder is already in the station");
                    return;
                }
                stations::add_folder(&station, picked);
            }
            Target::AdvertFolder(station) => {
                if picked.as_os_str().is_empty() { return; }
                let config = stations::config();
                if let Some(entry) = config.stations.iter().find(|entry| entry.name == station) {
                    if entry.advert_folders.iter().any(|folder| folder == picked) {
                        self.tell("This advert folder is already in the station");
                        return;
                    }
                    if entry.folders.iter().any(|folder| folder.starts_with(picked)) {
                        self.tell("Choose an advert folder separate from your music");
                        return;
                    }
                    stations::edit(|file| file.add_advert_folder(&station, picked));
                }
            }
            Target::Logo(station) => stations::edit(|file| file.set_logo(&station, Some(picked).filter(|path| !path.as_os_str().is_empty()))),
        }
    }

    fn act(&mut self, action: Action, confirmed: bool, config: &Config) {
        let (name, station) = match self.kind().cloned() {
            Some(ItemKind::Mine(name, station)) => (name, station),
            Some(ItemKind::Friend(station)) => (station.name(), Some(station)),
            _ => (String::new(), None),
        };
        match action {
            Action::Section => self.switch_section(1),
            Action::TuneIn => {
                let tuned = station.is_some_and(|station| larp::tune_in(station.hash));
                self.tell(&if tuned { format!("Tuned in to {name}") } else { "Get in a car to tune in".into() });
            }
            Action::Skip => {
                if let Some(station) = station {
                    stations::skip(&station, 1);
                }
            }
            Action::Rename => self.page = Page::Name { text: name.clone(), of: Some(name) },
            Action::Logo => self.pick(Kind::Image, Target::Logo(name)),
            Action::AddFolder => self.pick(Kind::Folder, Target::Folder(name)),
            Action::Adverts => {
                let config = stations::config();
                if let Some(entry) = config.stations.iter().find(|entry| entry.name == name) {
                    stations::edit(|file| file.set_station_advert(&name, "adverts", if entry.adverts { "no" } else { "yes" }));
                }
            }
            Action::AdvertEvery | Action::AdvertsPerBreak => self.change_adverts(action, 1),
            Action::AddAdvertFolder => self.pick(Kind::Folder, Target::AdvertFolder(name)),
            Action::RemoveFolder(_) | Action::RemoveAdvertFolder(_) | Action::RemoveStation if !confirmed => self.confirming = true,
            Action::RemoveAdvertFolder(folder) => stations::edit(|file| file.remove_advert_folder(&name, &folder)),
            Action::RemoveFolder(folder) => stations::edit(|file| file.remove_folder(&name, &folder)),
            Action::RemoveStation => {
                stations::edit(|file| file.remove_station(&name));
                self.in_details = false;
                self.tell(&format!("{name} is removed, its music files are untouched"));
            }
            Action::AddStation if config.stations.len() >= stations::MAX => self.tell(&format!("The radio holds {} stations at most", stations::MAX)),
            Action::AddStation => self.page = Page::Name { of: None, text: String::new() },
            Action::Volume | Action::TargetLufs | Action::MaxGain => {}
            Action::Normalize => stations::set("normalize_loudness", if config.normalize_loudness { "no" } else { "yes" }),
            Action::Share => stations::set("share", if config.share { "no" } else { "yes" }),
            Action::Key(setting) => self.page = Page::Key(setting),
        }
    }

    fn pick(&mut self, kind: Kind, target: Target) {
        let start = self.last_folder.clone().unwrap_or_else(stations::windows_music);
        self.page = Page::Pick { target, picker: Picker::new(kind, Some(start)) };
    }

    fn step(&mut self, by: isize) {
        let (at, count) = if self.in_details { (&mut self.row, self.view.rows.len()) } else { (&mut self.item, self.view.items.len()) };
        *at = at.saturating_add_signed(by).min(count.saturating_sub(1));
        if !self.in_details {
            (self.section, self.row, self.first_row) = (0, 0, 0);
        }
    }

    fn kind(&self) -> Option<&ItemKind> {
        self.view.items.get(self.item).map(|item| &item.kind)
    }

    fn tell(&mut self, text: &str) {
        self.notice = Some((text.to_string(), Instant::now()));
    }

    fn rebuild(&mut self) {
        let config = stations::config();
        let items = items(&config);
        let chosen = self.view.items.get(self.item).map(|item| (std::mem::discriminant(&item.kind), item.title.clone()));
        let kept = chosen.and_then(|chosen| items.iter().position(|item| (std::mem::discriminant(&item.kind), item.title.clone()) == chosen));
        self.item = kept.unwrap_or(self.item).min(items.len().saturating_sub(1));
        let count = items.get(self.item).map_or(0, |item| sections(&item.kind).len());
        self.section = self.section.min(count.saturating_sub(1));
        let rows = items.get(self.item).map(|item| rows(&item.kind, &config, self.section)).unwrap_or_default();
        self.images.retain(|_, image| image.is_some()); // retry asynchronous image creation only on refresh
        self.row = self.row.min(rows.len().saturating_sub(1));
        self.view = View { built: Some(Instant::now()), items, rows };
    }

    fn draw(&mut self, canvas: &Canvas) {
        let panel = WIDTH.min((canvas.width - 2.0 * SIDE).max(1.0));
        let left = ((canvas.width - panel) / 2.0).round();
        let bottom = HEIGHT - TOP;
        let body = TOP + HEAD + RULE;
        let split = (left + panel * LIST).round();
        let height = bottom - FOOT - body;
        canvas.rect([0.0, 0.0, canvas.width, HEIGHT], BACKDROP);
        canvas.rect([left + 5.0, TOP + 7.0, panel, bottom - TOP], 0x0000_0055);
        canvas.rect([left, TOP, panel, bottom - TOP], PANEL);
        canvas.rect([left, TOP, panel, HEAD], HEADER);
        canvas.rect([left + PAD, TOP + 21.0, 5.0, 42.0], ACCENT);
        canvas.text("VICEPULSE", [left + PAD + 18.0, TOP + HEAD / 2.0 - 9.0], 35.0, TEXT, Align::Left);
        canvas.text("Radio manager", [left + PAD + 20.0, TOP + HEAD / 2.0 + 22.0], SMALL, DIM, Align::Left);
        let n = self.view.items.len().saturating_sub(2);
        canvas.text(&format!("{n} {}", if n == 1 { "station" } else { "stations" }), [left + panel - PAD, TOP + HEAD / 2.0], NORMAL, AQUA, Align::Right);
        canvas.rule([left, TOP + HEAD, panel, RULE], RULE_COLORS);
        canvas.rect([left, body, split - left, height], SIDEBAR);
        canvas.rect([split, body, 1.0, height], LINE);
        self.draw_list(canvas, [left, body, split - left, height]);
        self.draw_page(canvas, [split + PAD, body + PAD, (left + panel - split - 2.0 * PAD).max(1.0), height - 2.0 * PAD]);
        self.draw_footer(canvas, [left, bottom - FOOT, panel, FOOT]);
    }

    fn draw_list(&mut self, canvas: &Canvas, [x, y, w, h]: [f32; 4]) {
        let top = y + 51.0;
        canvas.text("YOUR STATIONS", [x + PAD, y + 25.0], SMALL, DIM, Align::Left);
        let shown = ((h - 60.0).max(0.0) / ITEM) as usize;
        self.first_item = scroll(self.first_item, self.item, shown, self.view.items.len());
        let active = !self.in_details && matches!(self.page, Page::Details);
        let text = x + PAD + ITEM_LOGO + 14.0;
        let room = x + w - text - PAD;
        for (line, item) in self.view.items.iter().skip(self.first_item).take(shown).enumerate() {
            let top = top + line as f32 * ITEM;
            let middle = top + ITEM / 2.0;
            let selected = self.first_item + line == self.item;
            if selected { draw_selection(canvas, [x + 10.0, top + 3.0, w - 20.0, ITEM - 6.0], active); }
            let sign = match item.kind { ItemKind::Add => "+".into(), ItemKind::Settings => "S".into(), _ => initials(&item.title) };
            draw_logo(canvas, &mut self.images, item.logo, [x + PAD, middle - ITEM_LOGO / 2.0, ITEM_LOGO, ITEM_LOGO], &sign);
            let title = if item.detail.is_empty() { middle } else { middle - 12.0 };
            canvas.text(&fit(&item.title, room, NORMAL), [text, title], NORMAL, TEXT, Align::Left);
            if !item.detail.is_empty() {
                canvas.text(&fit(&item.detail, room, SMALL), [text, middle + 14.0], SMALL, if item.commercial { ACCENT } else { DIM }, Align::Left);
            }
        }
        draw_scroll(canvas, [x + w - 6.0, top, 3.0, (h - 60.0).max(0.0)], self.first_item, shown, self.view.items.len());
    }

    fn draw_page(&mut self, canvas: &Canvas, area: [f32; 4]) {
        match &self.page {
            Page::Details | Page::Key(_) => self.draw_details(canvas, area),
            Page::Name { of, text } => draw_name(canvas, area, if of.is_some() { "New name" } else { "Name of the station" }, text),
            Page::Pick { target, picker } => draw_picker(canvas, &mut self.images, area, target, picker),
        }
    }

    fn draw_details(&mut self, canvas: &Canvas, [x, y, w, h]: [f32; 4]) {
        let Some(item) = self.view.items.get(self.item) else { return; };
        let mut top = y + TITLE;
        let mine = matches!(item.kind, ItemKind::Mine(..));
        if mine || matches!(item.kind, ItemKind::Friend(_)) {
            canvas.rect([x, y, w, HERO - 14.0], CARD);
            let size = LOGO.min((w * 0.24).max(40.0));
            let text = x + size + 32.0;
            let room = w - size - 49.0;
            draw_logo(canvas, &mut self.images, item.logo, [x + 16.0, y + 16.0, size, size], &initials(&item.title));
            canvas.text(&fit(&item.title, room, BIG), [text, y + 34.0], BIG, TEXT, Align::Left);
            canvas.text(if item.commercial { "ON AIR" } else if item.progress.is_some() { "NOW PLAYING" } else { "STATION STATUS" }, [text, y + 65.0], SMALL, if item.commercial { ACCENT } else { AQUA }, Align::Left);
            canvas.text(&fit(&item.detail, room, NORMAL), [text, y + 93.0], NORMAL, TEXT, Align::Left);
            let bar = (room - 10.0).max(0.0);
            if let Some(progress) = item.progress.filter(|_| bar > 2.0) {
                canvas.rect([text, y + 115.0, bar, 3.0], LINE);
                if progress > 0.0 { canvas.rect([text, y + 115.0, bar * progress.clamp(0.0, 1.0), 3.0], if item.commercial { ACCENT } else { AQUA }); }
            }
            canvas.text(&fit(&item.songs, room, SMALL), [text, y + 137.0], SMALL, DIM, Align::Left);
            top = y + HERO;
        } else {
            draw_title(canvas, [x, y], &fit(&item.title, w, BIG), &fit(&item.songs, w, NORMAL));
            if matches!(item.kind, ItemKind::Add) {
                canvas.rect([x, top, w, 100.0], CARD);
                canvas.text("Create station", [x + PAD, top + 32.0], BIG, TEXT, Align::Left);
                canvas.text(if self.pad { "Press A to name your station." } else { "Press Enter to name your station." }, [x + PAD, top + 67.0], NORMAL, AQUA, Align::Left);
                return;
            }
        }
        let tabs = sections(&item.kind);
        let offset = usize::from(!tabs.is_empty());
        if !tabs.is_empty() {
            let focused = self.in_details && self.row == 0 && matches!(self.page, Page::Details);
            draw_tabs(canvas, [x, top, w, TABS - 10.0], tabs, self.section, focused);
            top += TABS;
        }
        let count = self.view.rows.len().saturating_sub(offset);
        let shown = ((y + h - top).max(0.0) / ROW) as usize;
        self.first_row = scroll(self.first_row, self.row.saturating_sub(offset), shown, count);
        if count == 0 {
            canvas.text("No tracks ready yet. Add music in Library.", [x + 12.0, top + 25.0], NORMAL, DIM, Align::Left);
        }
        for (line, row) in self.view.rows.iter().skip(offset + self.first_row).take(shown).enumerate() {
            let chosen = self.in_details && offset + self.first_row + line == self.row;
            let value = match &self.page {
                Page::Key(setting) if row.action == Action::Key(setting) => "Press a key",
                _ if chosen && self.confirming => if self.pad { "Press A again" } else { "Press Enter again" },
                _ => &row.value,
            };
            let adjustable = matches!(row.action, Action::Volume | Action::TargetLufs | Action::MaxGain | Action::AdvertEvery | Action::AdvertsPerBreak);
            let display = if adjustable { format!("<  {value}  >") } else if value.is_empty() { ">".into() } else { value.to_string() };
            draw_row(canvas, [x, top + line as f32 * ROW, w], &row.label, &display, chosen);
        }
        draw_scroll(canvas, [x + w + 7.0, top, 3.0, shown as f32 * ROW], self.first_row, shown, count);
    }

    fn draw_footer(&mut self, canvas: &Canvas, [x, y, w, h]: [f32; 4]) {
        canvas.rect([x, y, w, h], FOOTER);
        canvas.rect([x, y, w, 1.0], LINE);
        let on_adjust = self.view.rows.get(self.row).is_some_and(|row| matches!(row.action, Action::Section | Action::Volume | Action::TargetLufs | Action::MaxGain | Action::AdvertEvery | Action::AdvertsPerBreak));
        let (move_key, change_key, select, back) = if self.pad { ("D-pad", "Left / Right", "A", "B") } else { ("Up / Down", "Left / Right", "Enter", "Esc") };
        let hints: Vec<(&str, &str)> = match &self.page {
            Page::Details if !self.in_details => vec![(move_key, "Browse"), (select, "Open"), (back, "Close")],
            Page::Details if on_adjust => vec![(move_key, "Choose"), (change_key, "Change"), (back, "Stations")],
            Page::Details => vec![(move_key, "Choose"), (select, "Select"), (back, "Stations")],
            Page::Name { .. } => vec![("Keyboard", "Type"), (select, "Save"), (back, "Cancel")],
            Page::Key(_) => vec![("Keyboard", "Bind key"), (back, "Cancel")],
            Page::Pick { .. } => vec![(move_key, "Browse"), (select, "Select"), (back, "Back")],
        };
        let middle = y + 24.0;
        let mut at = x + PAD;
        for (key, does) in hints {
            let cap = width(key, SMALL) + 16.0;
            if at + cap + width(does, SMALL) + 24.0 > x + w { break; }
            canvas.rect([at, middle - 13.0, cap, 26.0], KEYCAP);
            canvas.text(key, [at + cap / 2.0, middle], SMALL, TEXT, Align::Middle);
            canvas.text(does, [at + cap + 8.0, middle], SMALL, DIM, Align::Left);
            at += cap + width(does, SMALL) + 32.0;
        }
        self.notice = self.notice.take().filter(|(_, at)| at.elapsed() < NOTICE);
        if let Some((text, _)) = &self.notice {
            canvas.text(&fit(text, w - 2.0 * PAD, SMALL), [x + PAD, y + 52.0], SMALL, AQUA, Align::Left);
        } else {
            let hint = if self.in_details && self.row == 0 && self.kind().is_some_and(|k| !sections(k).is_empty()) { "Choose a section, then move down to its options." }
                else if self.confirming { "Confirm again to remove. Audio files are never deleted." }
                else { "Changes are saved automatically." };
            canvas.text(hint, [x + PAD, y + 52.0], SMALL, DIM, Align::Left);
        }
    }

}

pub fn song_name(song: &Song) -> String {
    if song.artist.is_empty() {
        return song.title.clone();
    }
    format!("{} - {}", song.artist, song.title)
}

fn items(config: &Config) -> Vec<Item> {
    let mine = stations::mine();
    let own = config.stations.iter().take(stations::MAX).map(|entry| {
        let station = mine.iter().find(|station| station.name() == entry.name).cloned();
        let (detail, logo, songs, progress, commercial) = match &station {
            Some(station) => describe(station),
            None => ("Reading the songs".to_string(), None, String::new(), None, false),
        };
        Item { kind: ItemKind::Mine(entry.name.clone(), station), title: entry.name.clone(), detail, logo, songs, progress, commercial }
    });
    let friends = stations::friends().into_iter().map(|station| {
        let (detail, logo, songs, progress, commercial) = describe(&station);
        Item { title: station.name(), kind: ItemKind::Friend(station), detail, logo, songs, progress, commercial }
    });
    let plain = |kind, title: &str, about: &str| Item { kind, title: title.into(), detail: String::new(), logo: None, songs: about.into(), progress: None, commercial: false };
    let add = plain(ItemKind::Add, "Add a station", "Give it a name, then pick a folder of MP3, M4A or FLAC files");
    own.chain(friends).chain([add, plain(ItemKind::Settings, "Settings", "For every station")]).collect()
}

fn rows(kind: &ItemKind, config: &Config, section: usize) -> Vec<Row> {
    let row = |action, label: &str, value: &str| Row { action, label: label.to_string(), value: value.to_string() };
    let key = |setting, label, code| row(Action::Key(setting), label, keys::name(code).unwrap_or_default());
    let all = match kind {
        ItemKind::Mine(name, station) => {
            let Some(entry) = config.stations.iter().find(|entry| entry.name == *name) else {
                return Vec::new();
            };
            let songs = station.as_ref().map(|station| station.state().songs.clone()).unwrap_or_default();
            let logo = entry.logo.as_ref().and_then(|logo| logo.file_name()).map_or("VicePulse default".into(), |name| name.to_string_lossy());
            let mut rows = Vec::new();
            if section == 0 && !songs.is_empty() {
                rows.extend([row(Action::TuneIn, "Tune in", ""), row(Action::Skip, "Skip current item", "")]);
            }
            if section == 1 {
            rows.extend([row(Action::Rename, "Station name", name), row(Action::Logo, "Station artwork", &logo)]);
            rows.extend(entry.folders.iter().map(|folder| {
                let count = songs.iter().filter(|song| song.path.starts_with(folder)).count();
                row(Action::RemoveFolder(folder.clone()), &folder.display().to_string(), &count_songs(count))
            }));
            rows.push(row(Action::AddFolder, "Add music folder", ""));
            if config.stations.len() > 1 { rows.push(row(Action::RemoveStation, "Remove this station", "")); }
            }
            if section == 2 {
            rows.push(row(Action::Adverts, "Commercial breaks", if !entry.adverts { "Off" } else if entry.advert_folders.is_empty() { "On - choose a folder" } else { "On" }));
            rows.push(row(Action::AdvertEvery, "Break frequency", &format!("{} songs", entry.advert_every_songs)));
            rows.push(row(Action::AdvertsPerBreak, "Adverts per break", &entry.adverts_per_break.to_string()));
            rows.extend(entry.advert_folders.iter().map(|folder| {
                row(Action::RemoveAdvertFolder(folder.clone()), "Commercial folder", &folder.display().to_string())
            }));
            rows.push(row(Action::AddAdvertFolder, "Add commercial folder", "Browse"));
            }
            rows
        }
        ItemKind::Friend(_) => vec![row(Action::TuneIn, "Tune in", "")],
        ItemKind::Add => Vec::new(),
        ItemKind::Settings => vec![
            row(Action::Volume, "Volume", &format!("{:+} dB", config.volume)),
            row(Action::Normalize, "Loudness normalisation", if config.normalize_loudness { "Yes" } else { "No" }),
            row(Action::TargetLufs, "Target loudness", &format!("{} LUFS", config.target_lufs)),
            row(Action::MaxGain, "Maximum song boost", &format!("+{} dB", config.max_gain_db)),
            row(Action::Share, "Share stations in co-op", if config.share { "Yes" } else { "No" }),
            key("next", "Next song", config.next),
            key("back", "Previous song", config.back),
            key("menu", "This menu", config.menu),
        ],
    };
    if sections(kind).is_empty() { return all; }
    let mut visible = vec![row(Action::Section, "Section", "")];
    visible.extend(all.into_iter().filter(|entry| action_section(&entry.action) == section));
    visible
}

fn describe(station: &Station) -> (String, Option<u64>, String, Option<f32>, bool) {
    let mut state = station.state();
    let at = now();
    let slot = state.playing(at);
    let song = slot.and_then(|slot| state.songs.get(slot.song));
    let commercial = slot.is_some_and(|slot| state.advert_plan.is_some_and(|p| slot.song >= p.music));
    let detail = song.map(song_name).unwrap_or_else(|| if stations::busy() { "Reading the songs".into() } else { "No MP3, M4A or FLAC files found".into() });
    let progress = slot.map(|slot| {
        let length = slot.end.saturating_sub(slot.first).max(1);
        (at.saturating_sub(slot.first) as f32 / length as f32).clamp(0.0, 1.0)
    });
    let music = state.advert_plan.map_or(state.songs.len(), |plan| plan.music);
    let ads = state.songs.len().saturating_sub(music);
    let info = if ads > 0 { format!("{}  |  {} commercials", count_songs(music), ads) } else { format!("{}  |  {}", count_songs(music), hours(state.length())) };
    (detail, state.logo, info, progress, commercial)
}

fn change_target(config: &Config, by: f32) {
    stations::set("target_lufs", &(config.target_lufs + by).clamp(-24.0, -8.0).to_string());
}
fn change_max_gain(config: &Config, by: f32) {
    stations::set("max_gain_db", &(config.max_gain_db + by).clamp(0.0, 12.0).to_string());
}
fn change_volume(config: &Config, by: f32) {
    stations::set("volume", &(config.volume + by).clamp(config::VOLUME_MIN, config::VOLUME_MAX).to_string());
}

fn draw_picker(canvas: &Canvas, images: &mut HashMap<PathBuf, Option<i32>>, [x, y, w, h]: [f32; 4], target: &Target, picker: &Picker) {
    let (title, below) = match target {
        Target::NewStation(name) | Target::Folder(name) => (format!("Folder for {name}"), 0.0),
        Target::AdvertFolder(name) => (format!("Advert folder for {name}"), 0.0),
        Target::Logo(name) => (format!("Logo for {name}"), LOGO + PAD),
    };
    let place = picker.folder().map_or_else(|| "This PC".to_string(), |folder| folder.display().to_string());
    draw_title(canvas, [x, y], &fit(&title, w, BIG), &fit_end(&place, w, NORMAL));
    let top = y + TITLE;
    let shown = ((h - TITLE - below).max(0.0) / ROW) as usize;
    let first = picker.row().saturating_sub(shown / 2).min(picker.len().saturating_sub(shown));
    for (line, at) in (first..picker.len()).take(shown).enumerate() {
        let (label, value) = picker.line(at);
        draw_row(canvas, [x, top + line as f32 * ROW, w], &label, &value, at == picker.row());
    }
    draw_scroll(canvas, [x + w + 8.0, top, 4.0, shown as f32 * ROW], first, shown, picker.len());
    if let Some(image) = picker.image().and_then(|path| image_of(images, path)) {
        canvas.image(image, [x, y + h - LOGO, LOGO, LOGO]);
    }
}

fn draw_name(canvas: &Canvas, [x, y, w, _]: [f32; 4], title: &str, text: &str) {
    canvas.text(title, [x, y + 20.0], BIG, TEXT, Align::Left);
    canvas.rect([x, y + 62.0, w, 60.0], SELECTED);
    canvas.rect([x, y + 120.0, w, 2.0], ACCENT);
    canvas.text(&format!("{}_", fit_end(text, w - 60.0, BIG)), [x + 16.0, y + 92.0], BIG, TEXT, Align::Left);
}

fn draw_title(canvas: &Canvas, [x, y]: [f32; 2], title: &str, about: &str) {
    canvas.text(title, [x, y + 20.0], BIG, TEXT, Align::Left);
    canvas.text(about, [x, y + 62.0], NORMAL, DIM, Align::Left);
}

fn draw_tabs(canvas: &Canvas, [x, y, w, h]: [f32; 4], tabs: &[&str], selected: usize, focused: bool) {
    let gap = 6.0;
    let cell = ((w - gap * (tabs.len().saturating_sub(1)) as f32) / tabs.len().max(1) as f32).max(1.0);
    for (i, name) in tabs.iter().enumerate() {
        let left = x + i as f32 * (cell + gap);
        let active = i == selected;
        canvas.rect([left, y, cell, h], if active && focused { ACCENT } else if active { SELECTED } else { CARD });
        if active && !focused { canvas.rect([left, y + h - 3.0, cell, 3.0], ACCENT); }
        canvas.text(&fit(name, cell - 16.0, NORMAL), [left + cell / 2.0, y + h / 2.0], NORMAL, if active && focused { DARK_TEXT } else if active { TEXT } else { DIM }, Align::Middle);
    }
}

fn draw_row(canvas: &Canvas, [x, y, w]: [f32; 3], label: &str, value: &str, chosen: bool) {
    let middle = y + ROW / 2.0;
    let surface = [x, y + 3.0, w, ROW - 6.0];
    canvas.rect(surface, if chosen { SELECTED } else { CARD });
    if chosen { canvas.rect([x, y + 3.0, 4.0, ROW - 6.0], ACCENT); }
    let value = fit(value, w * 0.46, NORMAL);
    let room = w - 44.0 - width(&value, NORMAL);
    canvas.text(&fit_end(label, room, NORMAL), [x + 16.0, middle], NORMAL, TEXT, Align::Left);
    canvas.text(&value, [x + w - 16.0, middle], NORMAL, if chosen { TEXT } else if value == "On" || value == "Yes" { AQUA } else { DIM }, Align::Right);
}

fn initials(title: &str) -> String {
    title.split_whitespace().filter_map(|word| word.chars().next()).take(2).flat_map(char::to_uppercase).collect()
}

fn draw_logo(canvas: &Canvas, images: &mut HashMap<PathBuf, Option<i32>>, logo: Option<u64>, area: [f32; 4], sign: &str) {
    if let Some(image) = logo.and_then(|key| image_of(images, &logo::image_file(&folder::logos(), key))) {
        canvas.image(image, area);
        return;
    }
    let [x, y, w, h] = area;
    canvas.rect(area, EMPTY);
    canvas.text(sign, [x + w / 2.0, y + h / 2.0], BIG, TEXT, Align::Middle);
}

fn draw_selection(canvas: &Canvas, [x, y, w, h]: [f32; 4], active: bool) {
    canvas.rect([x, y, w, h], if active { SELECTED } else { HELD });
    if active {
        canvas.rect([x, y, 4.0, h], ACCENT);
    }
}

fn draw_scroll(canvas: &Canvas, [x, y, w, h]: [f32; 4], first: usize, shown: usize, count: usize) {
    if shown == 0 || count <= shown {
        return;
    }
    let part = h / count as f32;
    canvas.rect([x, y + first as f32 * part, w, shown as f32 * part], DIM);
}

fn image_of(images: &mut HashMap<PathBuf, Option<i32>>, path: &Path) -> Option<i32> {
    if let Some(known) = images.get(path) {
        return *known;
    }
    let image = vicehook::load_image(path.to_str()?);
    images.insert(path.to_path_buf(), image);
    image
}

fn scroll(first: usize, chosen: usize, shown: usize, count: usize) -> usize {
    if shown == 0 || count == 0 { return 0; }
    let lowest = (chosen + 1).saturating_sub(shown);
    first.clamp(lowest, chosen.max(lowest)).min(count.saturating_sub(shown))
}

fn count_songs(count: usize) -> String {
    if count == 1 { "1 song".into() } else { format!("{count} songs") }
}

fn hours(length: u64) -> String {
    let minutes = length / RATE / 60;
    if minutes < 60 { format!("{minutes} min") } else { format!("{} h {} min", minutes / 60, minutes % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Export a faithful layout fixture using exactly the renderer that the game
    // calls. Sample data only; no game API, music files or third-party assets.
    #[test]
    fn menu_layout_fixture() {
        let mut config = Config::default();
        config.play(PathBuf::from("F:/Music"));
        config.stations[0].adverts = true;
        config.stations[0].advert_folders = vec![PathBuf::from("F:/Commercials")];
        config.stations[0].advert_every_songs = 3;
        let station = Arc::new(Station::new(1, true, "My Radio"));
        station.state().songs = Arc::new(vec![Song { title:"Sample track".into(), length: 120 * RATE, ..Song::default() }]);
        let item = ItemKind::Mine("My Radio".into(), Some(station));
        let station_view = |kind, title: &str, detail: &str, logo, songs: &str, commercial| Item {
            kind, title: title.into(), detail: detail.into(), logo, songs: songs.into(),
            progress: Some(0.46), commercial,
        };
        let plain = |kind, title: &str, songs: &str| Item { kind, title: title.into(),
            detail: String::new(), logo: None, songs: songs.into(), progress: None, commercial: false };
        let mut menu = Menu { open: true, in_details: true, item: 0, section: 2, row: 1, pad: true, ..Menu::default() };
        menu.view.items = vec![
            station_view(item.clone(), "My Radio", "Commercial break", Some(1), "214 songs  |  12 commercials", true),
            station_view(ItemKind::Mine("Night Drive".into(), None), "Night Drive", "Pastel Coast - Neon Tide", None, "156 songs", false),
            station_view(ItemKind::Mine("Oldies Throwback".into(), None), "Oldies Throwback", "The Sunset Band - Blue Horizon", None, "98 songs", false),
            plain(ItemKind::Add, "Add a station", "Give it a name, then choose a music folder"),
            plain(ItemKind::Settings, "Settings", "For every station"),
        ];
        menu.view.rows = rows(&item, &config, menu.section);
        menu.images.insert(logo::image_file(&folder::logos(), 1), Some(1));
        let canvas = Canvas::preview(1920.0);
        menu.draw(&canvas);
        let html = canvas.preview_html();
        assert!(html.contains("VICEPULSE") && html.contains("Commercial break") && html.contains("Break frequency"));
        if let Ok(dir) = std::env::var("VICEPULSE_PREVIEW_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("icon.png"), include_bytes!("../assets/logo.png")).unwrap();
            std::fs::write(dir.join("menu.html"), html).unwrap();
            menu.section = 0; menu.row = 1; menu.first_row = 0;
            menu.view.items[0].detail = "Pastel Coast - Neon Tide".into();
            menu.view.items[0].commercial = false;
            menu.view.rows = rows(&item, &config, 0);
            let canvas = Canvas::preview(1920.0);
            menu.draw(&canvas);
            std::fs::write(dir.join("playback.html"), canvas.preview_html()).unwrap();
        }
        let narrow = Canvas::preview(1440.0);
        menu.draw(&narrow);
        assert!(!narrow.preview_html().contains("NaN"));
    }

    #[test]
    fn group_navigation_and_classification() {
        let mut config = Config::default();
        config.play(PathBuf::from("music"));
        let name = config.stations[0].name.clone();
        let item = ItemKind::Mine(name, None);
        assert_eq!(change_section(0, 3, -1), 2);
        assert_eq!(change_section(2, 3, 1), 0);
        let library = rows(&item, &config, 1);
        assert!(library.iter().any(|r| r.action == Action::AddFolder));
        assert!(!library.iter().any(|r| r.action == Action::Adverts));
        let ads = rows(&item, &config, 2);
        assert!(ads.iter().any(|r| r.action == Action::Adverts));
        assert!(ads.iter().any(|r| r.action == Action::AddAdvertFolder));
        let audio = rows(&ItemKind::Settings, &config, 0);
        let controls = rows(&ItemKind::Settings, &config, 1);
        assert!(audio.iter().any(|r| r.action == Action::Volume));
        assert!(controls.iter().any(|r| r.action == Action::Key("menu")));
        assert_eq!(scroll(9, 9, 0, 10), 0);
    }

    #[test]
    fn the_chosen_line_stays_in_sight() {
        assert_eq!(scroll(0, 3, 5, 10), 0);
        assert_eq!(scroll(0, 7, 5, 10), 3);
        assert_eq!(scroll(6, 2, 5, 10), 2);
        assert_eq!(scroll(9, 9, 5, 6), 1);
        assert_eq!(scroll(4, 0, 5, 3), 0);
    }

    #[test]
    fn lengths_read_like_hours() {
        assert_eq!(hours(250 * 60 * RATE), "4 h 10 min");
        assert_eq!(hours(59 * 60 * RATE), "59 min");
    }
}
