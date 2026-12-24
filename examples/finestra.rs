//! Prova della finestra vera, comandata da un elenco di passi:
//!     finestra passo...
//! aspetta:ms  clic:x,y  premi:x,y  lascia:x,y  sposta:x,y  rotella:x,y,dy  tasto:testo  scrivi:testo  foto:file.ppm  misura:nome
//! misure:larghezza,altezza  stato  chiudi (la X)
use palmix_themes::{app, i18n};
use slint::platform::{PointerEventButton::Left, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};
use std::rc::Rc;
use std::time::Duration;

fn number(path: &str, key: &str) -> u64 {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()).unwrap_or(0)
}

fn cpu() -> u64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    s.rsplit(')').next().unwrap().split_whitespace().skip(11).take(2).filter_map(|v| v.parse::<u64>().ok()).sum()
}

fn step(app: &app::App, s: &str) -> u64 {
    let (what, arg) = s.split_once(':').unwrap_or((s, ""));
    let n: Vec<f32> = arg.split(',').filter_map(|v| v.parse().ok()).collect();
    let at = || LogicalPosition::new(n[0], n[1]);
    let w = app.window.window();
    match what {
        "aspetta" => return n[0] as u64,
        "clic" => {
            for e in [WindowEvent::PointerMoved { position: at() }, WindowEvent::PointerPressed { position: at(), button: Left },
                      WindowEvent::PointerReleased { position: at(), button: Left }] {
                w.dispatch_event(e);
            }
        }
        "premi" => w.dispatch_event(WindowEvent::PointerPressed { position: at(), button: Left }),
        "lascia" => w.dispatch_event(WindowEvent::PointerReleased { position: at(), button: Left }),
        "sposta" => w.dispatch_event(WindowEvent::PointerMoved { position: at() }),
        "rotella" => w.dispatch_event(WindowEvent::PointerScrolled { position: at(), delta_x: 0.0, delta_y: n[2] }),
        "tasto" | "scrivi" => {
            let keys: Vec<SharedString> = match arg {
                "esc" => vec![slint::platform::Key::Escape.into()],
                "tab" => vec![slint::platform::Key::Tab.into()],
                "invio" => vec![slint::platform::Key::Return.into()],
                _ => arg.chars().map(|c| c.to_string().into()).collect(),
            };
            for text in keys {
                w.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
                w.dispatch_event(WindowEvent::KeyReleased { text });
            }
        }
        "foto" => {
            let p = w.take_snapshot().unwrap();
            let mut out = format!("P6 {} {} 255\n", p.width(), p.height()).into_bytes();
            out.extend(p.as_slice().iter().flat_map(|p| [p.r, p.g, p.b]));
            std::fs::write(arg, out).unwrap();
        }
        "misura" => println!("{arg}: PSS {} MB, propria {} MB, cpu totale {} centesimi", number("/proc/self/smaps_rollup", "Pss:") / 1024,
                             number("/proc/self/smaps_rollup", "Private_Dirty:") / 1024, cpu()),
        "stato" => println!("{} manca={}", app.state(), app.window.get_missing()),
        "misure" => w.set_size(slint::LogicalSize::new(n[0], n[1])),
        "chiudi" => w.dispatch_event(WindowEvent::CloseRequested),
        "visibile" => println!("visibile: {}", w.is_visible()),
        _ => panic!("passo sconosciuto: {s}"),
    }
    20
}

fn next(app: Rc<app::App>, mut steps: std::vec::IntoIter<String>) {
    let Some(s) = steps.next() else {
        println!("FINE");
        let _ = slint::quit_event_loop();
        return;
    };
    let wait = step(&app, &s);
    slint::Timer::single_shot(Duration::from_millis(wait), move || next(app, steps));
}

fn main() {
    i18n::set_language("");
    let app = app::open().unwrap();
    let steps: Vec<String> = std::env::args().skip(1).collect();
    slint::Timer::single_shot(Duration::from_millis(300), move || next(app, steps.into_iter()));
    slint::run_event_loop_until_quit().unwrap();
    std::process::exit(0);
}
