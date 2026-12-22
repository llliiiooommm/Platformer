mod art;
mod audio;
mod profile;
mod strings;
use macroquad::prelude::*;
use platformer::{clamp_dt, game::*};
use profile::Profile;
use strings::txt;
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Play,
    Pause,
    Settings,
    Credits,
    Death,
    Win,
}
use Screen::*;
fn conf() -> Conf {
    Conf {
        window_title: "Deep Night".into(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}
fn label(f: &Font, s: &str, y: f32, size: u16, c: Color) {
    let w = measure_text(s, Some(f), size, 1.).width;
    draw_text_ex(
        s,
        640. - w / 2.,
        y,
        TextParams {
            font: Some(f),
            font_size: size,
            color: c,
            ..Default::default()
        },
    );
}
fn pressed(k: KeyCode) -> bool {
    is_key_pressed(k)
}

fn capture(
    input: &mut Input,
    down: impl Fn(KeyCode) -> bool,
    tap: impl Fn(KeyCode) -> bool,
    mouse: bool,
) {
    use KeyCode::*;
    input.dir = f32::from(down(D) || down(Right)) - f32::from(down(A) || down(Left));
    input.held = down(W) || down(Space) || down(Up);
    input.fast_fall = down(S) || down(Down);
    // Keep edges until the next physics step, even at >120 FPS.
    input.jump |= tap(W) || tap(Space) || tap(Up);
    input.dash |= tap(K) || tap(LeftShift) || tap(RightShift);
    input.push |= tap(J) || mouse;
    input.enter |= tap(E) || tap(Enter);
}
#[macroquad::main(conf)]
async fn main() {
    let Ok(font) = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSerif.ttf"))
    else {
        eprintln!("Invalid DejaVuSerif.ttf");
        return;
    };
    let art = match art::Art::load() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Deep-Night: {e}");
            return;
        }
    };
    let f = &font;
    let path = profile::path();
    let mut cfg = path.as_deref().map(Profile::load).unwrap_or_default();
    if cfg.full {
        set_fullscreen(true)
    }
    let sound = audio::Audio::new().await;
    let mut screen = Menu;
    let mut previous = Menu;
    let mut sel = 0;
    let mut g = Game::new(0);
    let mut acc = 0.;
    let mut input = Input::default();

    let target = render_target(1280, 720);
    target.texture.set_filter(FilterMode::Nearest);
    let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., 1280., 720.));
    camera.render_target = Some(target.clone());
    loop {
        let old = cfg;
        let from = screen;
        let tr = |k: &'static str| txt(old.ru, k);
        let back = pressed(KeyCode::Escape) || pressed(KeyCode::Backspace);
        let ok = pressed(KeyCode::Enter) || pressed(KeyCode::E);
        set_camera(&camera);
        clear_background(BLACK);
        if screen == Play {
            if back {
                screen = Pause;
                input = Input::default()
            } else {
                capture(
                    &mut input,
                    is_key_down,
                    pressed,
                    is_mouse_button_pressed(MouseButton::Left),
                );
                acc += clamp_dt(get_frame_time());
                while acc >= T {
                    g.tick(input);
                    input = Input {
                        dir: input.dir,
                        held: input.held,
                        fast_fall: input.fast_fall,
                        ..Default::default()
                    };
                    acc -= T;
                }
                if g.won {
                    screen = Win;
                    cfg.cp = None
                } else if g.hero.hp <= 0 {
                    screen = Death
                } else {
                    cfg.cp = Some(g.room)
                }
            }
            art.world(&g);
            label(
                f,
                &format!(
                    "{}    /    {:02}    ·    {} : {}",
                    tr(["forest", "ruins", "crypt"][g.room / 3]),
                    g.room + 1,
                    if g.room == MAPS.len() - 1 {
                        tr("boss")
                    } else {
                        tr("keys")
                    },
                    if g.room == MAPS.len() - 1 {
                        g.foes.first().map_or(0, |e| e.hp as usize)
                    } else {
                        g.keys.len()
                    }
                ),
                53.,
                23,
                WHITE,
            );
            label(
                f,
                tr(if g.gate() {
                    "gate"
                } else if g.unlocked() {
                    "clear"
                } else if g.clock < 1.7 {
                    "saved"
                } else if g.keys.iter().any(|(x, _)| (x - g.hero.x).abs() < 430.)
                    || g.hero.x > g.end - 300.
                {
                    "learn"
                } else if !g.shots.is_empty() || g.room == 7 {
                    "parry"
                } else {
                    "controls"
                }),
                682.,
                21,
                art::GOLDEN,
            );
        } else {
            art.backdrop(get_time() as f32);
            draw_rectangle(0., 0., 1280., 720., Color::new(0., 0., 0.04, 0.10));
            draw_rectangle(340., 175., 600., 437., Color::new(0.03, 0.04, 0.09, 0.85));
            let (title, items): (&str, &[&str]) = match screen {
                Menu => ("title", &["new", "continue", "settings", "credits", "quit"]),
                Pause => ("pause", &["resume", "restart", "settings", "menu"]),
                Death => ("dead", &["restart", "menu"]),
                Win => ("win", &["new", "menu"]),
                Settings => (
                    "settings",
                    &[
                        "language", "volume", "music", "sfx", "full", "reset", "back",
                    ],
                ),
                Credits => ("credits", &["back"]),
                Play => unreachable!(),
            };
            label(f, tr(title), 113., 58, art::GOLDEN);
            if screen == Menu {
                label(f, tr("story"), 151., 23, WHITE)
            }
            for y in [175., 612.] {
                draw_line(340., y, 940., y, 2., art::GOLDEN);
                draw_poly(640., y, 4, 9., 0., art::GOLDEN)
            }
            if screen == Credits {
                label(f, "John   /   Rust + Macroquad", 300., 28, WHITE);
                label(f, tr("art"), 360., 20, WHITE)
            }
            if screen == Win {
                label(f, tr("victory"), 280., 27, WHITE)
            }
            let n = items.len();
            let down = pressed(KeyCode::Down) || pressed(KeyCode::S);
            let up = pressed(KeyCode::Up) || pressed(KeyCode::W);
            if up || down {
                sel = (sel + if down { 1 } else { n - 1 }) % n;
                g.sounds.push(Event::Menu)
            }
            for (j, k) in items.iter().enumerate() {
                let y = 405.
                    + (j as f32 - (n - 1) as f32 / 2.) * 54.
                    + if screen == Credits || screen == Win {
                        70.
                    } else {
                        0.
                    };
                let disabled = *k == "continue" && cfg.cp.is_none();
                let c = if disabled {
                    GRAY
                } else if j == sel {
                    art::GOLDEN
                } else {
                    WHITE
                };
                if j == sel {
                    draw_rectangle(370., y - 33., 540., 46., Color::new(0.34, 0.4, 0.8, 0.35));
                    for x in [390., 890.] {
                        draw_poly(x, y - 10., 4, 6., 0., c)
                    }
                }
                let s = match *k {
                    "language" => format!(
                        "{}   ·   {}",
                        tr(k),
                        if cfg.ru { "Русский" } else { "English" }
                    ),
                    "volume" | "music" | "sfx" => {
                        format!("{}   ·   {}%", tr(k), cfg.vol[j - 1] * 10)
                    }
                    "full" => format!(
                        "{}   ·   {}",
                        tr(k),
                        tr(if cfg.full { "on" } else { "off" })
                    ),
                    _ => tr(k).into(),
                };
                label(f, &s, y, 28, c)
            }
            label(
                f,
                if screen == Menu {
                    tr("hint")
                } else if screen == Settings {
                    "← / →     ·     Enter     ·     Esc"
                } else {
                    tr("controls")
                },
                675.,
                21,
                WHITE,
            );
            let left = pressed(KeyCode::Left) || pressed(KeyCode::A);
            if back {
                screen = match screen {
                    Pause => Play,
                    Settings => previous,
                    _ => Menu,
                }
            } else if screen == Menu && pressed(KeyCode::L) {
                cfg.ru = !cfg.ru
            } else if ok
                || (screen == Settings
                    && sel <= 4
                    && (left || pressed(KeyCode::Right) || pressed(KeyCode::D)))
            {
                match items[sel] {
                    "quit" => break,
                    "continue" if cfg.cp.is_none() => {}
                    "new" | "restart" | "continue" => {
                        if items[sel] == "new" {
                            cfg.cp = Some(0)
                        }
                        g = Game::new(cfg.cp.unwrap_or_default());
                        input = Input::default();
                        screen = Play
                    }
                    "settings" => {
                        previous = screen;
                        screen = Settings
                    }
                    "back" if screen == Settings => screen = previous,
                    "credits" => screen = Credits,
                    "resume" => screen = Play,
                    "language" => cfg.ru = !cfg.ru,
                    "volume" | "music" | "sfx" => {
                        let v = &mut cfg.vol[sel - 1];
                        *v = if left {
                            v.saturating_sub(1)
                        } else if ok && *v == 10 {
                            0
                        } else {
                            (*v + 1).min(10)
                        }
                    }
                    "full" => cfg.full = !cfg.full,
                    "reset" => {
                        cfg = Profile {
                            cp: cfg.cp,
                            ..Default::default()
                        }
                    }
                    _ => screen = Menu,
                }
            }
        }
        if old.full != cfg.full {
            set_fullscreen(cfg.full)
        }
        if old != cfg {
            if let Some(p) = &path {
                if let Err(e) = cfg.store(p) {
                    eprintln!("Save: {e}")
                }
            } else {
                eprintln!("Missing data directory")
            }
        }
        if from != screen {
            sel = 0
        }
        if from != Play && (from != screen || old != cfg) {
            g.sounds.push(Event::Menu)
        }
        sound.play(
            &mut g.sounds,
            cfg.vol,
            screen == Pause || screen == Settings && previous == Pause,
        );
        set_default_camera();
        clear_background(BLACK);
        let size = vec2(1280., 720.) * (screen_width() / 1280.).min(screen_height() / 720.);
        draw_texture_ex(
            &target.texture,
            (screen_width() - size.x) / 2.,
            (screen_height() - size.y) / 2.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                flip_y: true,
                ..Default::default()
            },
        );
        next_frame().await;
    }
}
#[test]
fn language() {
    assert_eq!(txt(true, "new"), "Новая игра");
    assert_eq!(txt(false, "new"), "New Game")
}

#[cfg(target_os = "linux")]
#[test]
fn physical_controls() {
    use macroquad::miniquad::native::game_key;
    use KeyCode::*;
    for (xkb, expected) in [
        (25, W),
        (26, E),
        (38, A),
        (39, S),
        (40, D),
        (44, J),
        (45, K),
        (46, L),
    ] {
        assert_eq!(game_key(xkb - 8), Some(expected));
    }
    assert_eq!(game_key(57), None);
}
#[test]
fn controls() {
    use KeyCode::*;
    let sample = |keys: &[KeyCode]| {
        let mut i = Input::default();
        capture(&mut i, |k| keys.contains(&k), |k| keys.contains(&k), false);
        i
    };
    let i = sample(&[D, W, J]);
    assert_eq!(i.dir, 1.);
    assert!(i.held && i.jump && i.push);
    assert_eq!(sample(&[A]).dir, -1.);
    assert_eq!(sample(&[D, A]).dir, 0.);
    assert!(sample(&[S]).fast_fall && sample(&[K]).dash && sample(&[E]).enter);
    let mut i = Input::default();
    capture(&mut i, |k| k == D, |_| false, false);
    assert_eq!(i.dir, 1.);
    assert!(!i.push);
    capture(&mut i, |_| false, |_| false, false);
    assert_eq!(i.dir, 0.);
    assert!(sample(&[Up]).held && sample(&[Space]).jump && sample(&[LeftShift]).dash);
}
