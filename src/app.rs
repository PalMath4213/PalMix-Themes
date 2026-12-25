//! La finestra: ogni scelta finisce nel file del tema, e PalMix se ne accorge.
use crate::i18n::t;
use crate::look::{self, is_color, Look, Mine, Stamp, THEMES};
use crate::{link, paths};
use slint::winit_030::{winit, WinitWindowAccessor};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

slint::include_modules!();

const PALMIX: &str = "https://github.com/PalMath4213/PalMix/releases/latest";

pub struct App {
    pub window: Themes,
    mine: RefCell<Vec<Mine>>,
    dirty: Cell<bool>,
    stamp: Cell<Stamp>,
}

thread_local!(static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) });

pub fn run() -> Result<(), slint::PlatformError> {
    let app = open()?;
    slint::run_event_loop_until_quit()?;
    app.flush();
    Ok(())
}

fn strings(list: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from_iter(list.into_iter().map(SharedString::from)))
}

/// Colori proposti, con un grigio visibile per quello di base.
fn theme_colors() -> ModelRc<Color> {
    ModelRc::new(VecModel::from_iter(THEMES.iter().map(|(_, c)| hex(c).unwrap_or(Color::from_rgb_u8(0x74, 0x78, 0x82)))))
}

fn paint(theme: &Theme, look: &Look) {
    theme.set_accent(hex(&look.color).unwrap_or_default());
    theme.set_strength(look.strength);
    theme.set_black(look.black);
    theme.set_corners(look.corners as i32);
}

fn hex(color: &str) -> Option<Color> {
    u32::from_str_radix(color.strip_prefix('#')?, 16).ok().map(|c| Color::from_argb_encoded(0xff00_0000 | c))
}

/// Apre un indirizzo o una cartella con il programma del sistema.
fn open_outside(target: &std::ffi::OsStr) {
    #[cfg(windows)]
    unsafe {
        use windows::core::{w, HSTRING};
        use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL);
    }
    #[cfg(not(windows))]
    if let Ok(mut child) = std::process::Command::new("xdg-open").arg(target).stdout(std::process::Stdio::null()).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// Porta la finestra davanti alle altre.
fn bring_forward(window: &slint::Window) {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let _ = window.hide(); // su Wayland una finestra non può farsi avanti da sola: si riapre
    }
    let _ = window.show();
    window.set_minimized(false);
    window.with_winit_window(|w: &winit::window::Window| w.focus_window());
}

fn code(c: Color) -> String {
    if c.alpha() == 0 { String::new() } else { format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue()) }
}

fn style(name: &str, l: &Look) -> Style {
    Style {
        name: name.into(), color: hex(&l.color).unwrap_or_default(), strength: l.strength, black: l.black,
        arrange: l.layout as i32, tiles: l.tiles as i32, size: l.size as i32, corners: l.corners as i32,
    }
}

fn look(s: &Style) -> Look {
    Look {
        color: code(s.color), strength: (s.strength * 100.0).round() / 100.0, black: s.black,
        layout: s.arrange as u8, tiles: s.tiles as u8, size: s.size as u8, corners: s.corners as u8,
    }
}

fn ready() -> impl Iterator<Item = (&'static str, Look)> {
    look::READY.iter().map(|(name, color, l)| (*name, Look { color: (*color).into(), ..l.clone() }))
}

macro_rules! on {
    ($app:ident . $event:ident ( $($arg:ident),* ) $body:block) => {{
        let weak = Rc::downgrade(&$app);
        $app.window.$event(move |$($arg),*| {
            if let Some($app) = weak.upgrade() { $body }
        });
    }};
}

pub fn open() -> Result<Rc<App>, slint::PlatformError> {
    slint::BackendSelector::new().backend_name("winit".into()).renderer_name("software".into()).select()?;
    let _ = slint::set_xdg_app_id("org.palmix.Themes");
    let window = Themes::new()?;
    let app = Rc::new(App { window, mine: RefCell::new(look::load_mine()), dirty: Cell::new(false), stamp: Cell::new(None) });
    let w = &app.window;
    w.global::<Tr>().on_translate(|text, _| t(&text).into());
    w.set_app_name(format!("PalMix {}", t("Temi")).into());
    let names = |list: &[&str]| strings(list.iter().map(|s| s.to_string()));
    w.set_layouts(names(&look::LAYOUTS));
    w.set_tiles(names(&look::TILES));
    w.set_sizes(names(&look::SIZES));
    w.set_corners(names(&look::CORNERS));
    w.set_colors(theme_colors());
    w.set_color_names(names(&THEMES.map(|(n, _)| n)));
    w.set_ready(ModelRc::new(VecModel::from_iter(ready().map(|(n, l)| style(&t(n), &l)))));
    app.show_mine();

    on!(app.on_get_palmix() { let _ = &app; open_outside(PALMIX.as_ref()); });
    on!(app.on_edited() { app.edited(); });
    on!(app.on_pick_ready(i) { if let Some((_, l)) = ready().nth(i as usize) { app.put(&l); } });
    on!(app.on_pick_mine(i) {
        let l = app.mine.borrow().get(i as usize).map(|m| m.look.clone());
        if let Some(l) = l { app.put(&l); }
    });
    on!(app.on_remove_mine(i) {
        if (i as usize) < app.mine.borrow().len() {
            app.mine.borrow_mut().remove(i as usize);
            look::save_mine(&app.mine.borrow());
            app.show_mine();
            app.mark();
        }
    });
    on!(app.on_pick_color(i) {
        let mut l = look(&app.window.get_look());
        l.color = THEMES[(i as usize).min(THEMES.len() - 1)].1.into();
        app.put(&l);
    });
    on!(app.on_mixed() {
        let w = &app.window;
        let c = Color::from_hsva(w.get_hue().min(0.9999) * 360.0, w.get_saturation(), w.get_brightness(), 1.0);
        app.recolor(c);
        w.set_code(code(c).into());
    });
    on!(app.on_typed() {
        let text = app.window.get_code().trim().to_lowercase();
        let text = if text.starts_with('#') || text.is_empty() { text } else { format!("#{text}") };
        if is_color(&text) {
            let c = hex(&text).unwrap_or_default();
            app.recolor(c);
            app.show_mix(c);
        }
    });
    on!(app.on_save() {
        let name: String = app.window.get_new_name().trim().chars().take(40).collect();
        if name.is_empty() { return; }
        let l = look(&app.window.get_look());
        {
            let mut mine = app.mine.borrow_mut();
            match mine.iter_mut().find(|m| m.name == name) {
                Some(m) => m.look = l, // stesso nome: si aggiorna
                None => mine.push(Mine { name, look: l }),
            }
            look::save_mine(&mine);
        }
        app.window.set_new_name("".into());
        app.show_mine();
        app.window.invoke_show_mine_list();
        app.mark();
    });

    app.window.set_missing(paths::palmix().is_empty());
    app.reload();
    app.window.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });
    app.window.show()?;
    let (mut asked, mut found) = (link::asked(), paths::palmix().len());
    // trascinando un cursore si salva al massimo una quindicina di volte al secondo
    let timer = Box::leak(Box::new(slint::Timer::default()));
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(70), move || {
        if let Some(app) = APP.with_borrow(Clone::clone) {
            app.flush();
            let now = paths::palmix().len();
            if now != found {
                found = now;
                app.window.set_missing(now == 0);
                link::announce(); // PalMix è stato aperto per la prima volta adesso
            }
            if link::asked() != asked {
                asked = link::asked();
                bring_forward(app.window.window());
            }
            if app.stamp.get() != Look::stamp() {
                app.reload(); // il colore è stato cambiato da PalMix o dal telefono
            }
        }
    });
    APP.set(Some(app.clone()));
    Ok(app)
}

impl App {
    fn reload(&self) {
        self.stamp.set(Look::stamp());
        self.display(&Look::load());
    }

    /// Mostra un tema e lo applica.
    fn put(&self, l: &Look) {
        self.display(l);
        self.dirty.set(true);
        self.flush();
    }

    fn display(&self, l: &Look) {
        let s = style("", l);
        self.show_mix(s.color);
        self.window.set_code(l.color.as_str().into());
        self.window.set_look(s);
        self.mark();
    }

    fn show_mix(&self, c: Color) {
        let v = c.to_hsva();
        if c.alpha() == 0 {
            self.window.set_saturation(0.0);
            self.window.set_brightness(0.5);
        } else {
            if v.saturation > 0.0 && v.value > 0.0 {
                self.window.set_hue(v.hue / 360.0);
            }
            self.window.set_saturation(v.saturation);
            self.window.set_brightness(v.value);
        }
    }

    fn recolor(&self, c: Color) {
        let mut s = self.window.get_look();
        s.color = c;
        self.window.set_look(s);
        self.edited();
    }

    fn edited(&self) {
        self.dirty.set(true);
        self.mark();
    }

    /// Colora questa finestra e segna quale tema è in uso.
    fn mark(&self) {
        let w = &self.window;
        let now = look(&w.get_look());
        paint(&w.global::<Theme>(), &now);
        w.set_color_current(THEMES.iter().position(|(_, c)| *c == now.color).map_or(-1, |i| i as i32));
        w.set_ready_current(ready().position(|(_, l)| l == now).map_or(-1, |i| i as i32));
        w.set_mine_current(self.mine.borrow().iter().position(|m| m.look == now).map_or(-1, |i| i as i32));
    }

    fn show_mine(&self) {
        let list: Vec<Style> = self.mine.borrow().iter().map(|m| style(&m.name, &m.look)).collect();
        self.window.set_mine(ModelRc::new(VecModel::from(list)));
    }

    fn flush(&self) {
        if self.dirty.replace(false) {
            look(&self.window.get_look()).save();
            self.stamp.set(Look::stamp());
        }
    }

    pub fn state(&self) -> String {
        format!("{:?} miei={} pronto={} mio={}", look(&self.window.get_look()), self.window.get_mine().row_count(),
            self.window.get_ready_current(), self.window.get_mine_current())
    }
}
