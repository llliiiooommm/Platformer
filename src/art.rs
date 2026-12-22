use macroquad::prelude::*;
use platformer::{game::Game, ActorState::*, AiState, EnemyKind::*};
pub const GOLDEN: Color = Color::new(1., 0.84, 0.54, 1.);
const HERO: &[u8] = include_bytes!("../Deep-Night/Player.png");
const WORLD: &[u8] = include_bytes!("../Deep-Night/Tiles-and-Enemies.png");
fn decode(data: &[u8], size: (u16, u16)) -> Result<Image, String> {
    let mut img = Image::from_file_with_format(data, None).map_err(|e| e.to_string())?;
    if (img.width, img.height) != size {
        return Err(format!("Expected {size:?}"));
    }
    for px in img.get_image_data_mut() {
        if px[..3] == [27, 25, 25] {
            px[3] = 0
        }
    }
    Ok(img)
}
fn texture(data: &[u8], size: (u16, u16)) -> Result<Texture2D, String> {
    let tex = Texture2D::from_image(&decode(data, size)?);
    tex.set_filter(FilterMode::Nearest);
    Ok(tex)
}
type Frame = [u16; 4];
fn draw(tex: &Texture2D, [u, v, w, h]: Frame, x: f32, y: f32, z: f32, c: Color) {
    debug_assert!(f32::from(u + w) <= tex.width() && f32::from(v + h) <= tex.height());
    let rect = Rect::new(u.into(), v.into(), w.into(), h.into());
    draw_texture_ex(
        tex,
        x.round(),
        y.round(),
        c,
        DrawTextureParams {
            source: Some(rect),
            dest_size: Some(vec2(rect.w, rect.h) * z.abs()),
            flip_x: z < 0.,
            ..Default::default()
        },
    )
}
fn color(rgb: u32) -> Color {
    Color::from_hex(rgb)
}
fn light(x: f32, y: f32, r: f32, c: Color) {
    for i in 1..=8 {
        draw_circle(x, y, r * i as f32 / 8., Color { a: 0.045, ..c })
    }
}
pub struct Art {
    hero: Texture2D,
    tiles: Texture2D,
}
impl Art {
    pub fn load() -> Result<Self, String> {
        Ok(Self {
            hero: texture(HERO, (160, 128)).map_err(|e| format!("Player.png: {e}"))?,
            tiles: texture(WORLD, (208, 152)).map_err(|e| format!("Tiles-and-Enemies.png: {e}"))?,
        })
    }
    fn tile(&self, f: Frame, x: f32, y: f32, z: f32) {
        draw(&self.tiles, f, x, y, z, WHITE)
    }
    fn sky(&self, zone: usize, cam: f32, t: f32) {
        let horizon = color([0x416582, 0x4589a4, 0xa05e9a][zone]);
        clear_background(color(0x0e1028));
        for i in 0..45 {
            draw_rectangle(
                0.,
                i as f32 * 16.,
                1280.,
                16.,
                Color {
                    a: i as f32 / 49.,
                    ..horizon
                },
            )
        }
        for i in 0..97 {
            let k = i as f32;
            let x = (k * 347. - cam * 0.08).rem_euclid(1280.);
            let y = (k * 149.).rem_euclid(440.);
            if i % 9 == 0 {
                self.tile([88, 16 + ((t * 4. + k) as u16 % 6) * 9, 7, 9], x, y, 2.)
            } else {
                draw_rectangle(x, y, 3., 3., color(0xbcc6ea))
            }
        }
        let mx = 1030. - cam * 0.035;
        light(mx, 151., 174., GOLDEN);
        self.tile(
            [[26, 64, 12, 16], [186, 136, 12, 16], [130, 64, 12, 16]][zone],
            mx - 54.,
            79.,
            9.,
        );
        for (i, c) in [0x30345a, 0x212446, 0x151932].iter().enumerate() {
            let l = i as f32;
            for j in 0..82 {
                let n = j as f32;
                let x = (n * 20. - cam * (0.12 + l * 0.13)).rem_euclid(1640.) - 140.;
                let y = ((327. + l * 88. + (n * 0.17 + l).sin() * 67. + (n * 0.51).cos() * 23.)
                    / 6.)
                    .round()
                    * 6.;
                draw_rectangle(x.floor(), y, 21., 720. - y, color(*c));
                if j % 5 == 0 {
                    for k in 0..15 {
                        let w = (k + 1) as f32 * 3.;
                        let a = y - 104. + k as f32 * 8.;
                        draw_rectangle(x - w, a, w * 2., 9., color(*c))
                    }
                }
            }
        }
    }
    fn ground(&self, zone: usize, x: f32, y: f32, width: f32) {
        let base = if zone == 0 { 0 } else { 104 };
        let tint = if zone == 2 { color(0xffa4ef) } else { WHITE };
        draw_rectangle(x, y, width, 720. - y, color(0x100f20));
        for i in 0..(width / 60.) as i32 {
            let xx = x + 60. * i as f32;
            draw(&self.tiles, [base + 16, 16, 12, 8], xx, y, 5., tint);
            draw(&self.tiles, [base + 16, 32, 12, 6], xx, y + 40., 5., tint);
            if i % 2 == 0 {
                draw(
                    &self.tiles,
                    [base, 72, 12, 12],
                    xx,
                    y + 75.,
                    5.,
                    Color { a: 0.58, ..tint },
                )
            }
        }
    }
    pub fn backdrop(&self, t: f32) {
        self.sky(0, 0., t);
        self.ground(0, 0., 600., 1320.);
        for x in [20., 240., 890., 1170.] {
            self.tile([24, 88, 16, 8], x, 552., 6.);
            self.tile([24, 96, 8, 8], x + 50., 560., 5.)
        }
        self.tile([72, 120, 16, 16], 1000., 456., 9.);
        draw(
            &self.hero,
            [16 * ((t * 9.) as u16 % 8), 0, 16, 16],
            110. + (t * 1.6).sin() * 42.,
            472.,
            8.,
            WHITE,
        );
        self.tile([112, 120, 8, 8], 1128., 536., 8.);
    }
    pub fn world(&self, g: &Game) {
        let zone = g.room / 3;
        let cam = g.cam.round();
        let t = g.clock;
        self.sky(zone, cam, t);
        for r in &g.tiles {
            let x = r.x - cam;
            if x + r.w < 0. || x > 1280. {
                continue;
            }
            self.ground(zone, x, r.y, r.w);
            if r.w > 100. {
                let n = (r.x / 240.) as usize;
                if zone == 0 {
                    self.tile(
                        if n.is_multiple_of(2) {
                            [24, 88, 16, 8]
                        } else {
                            [40, 64, 16, 8]
                        },
                        x + 10.,
                        r.y - 40.,
                        5.,
                    );
                    self.tile([88, 0, 8, 8], x + 175., r.y - 40., 5.)
                } else {
                    draw(
                        &self.tiles,
                        [128, 88, 16, 8],
                        x + 12.,
                        r.y - 40.,
                        5.,
                        if zone == 2 { PINK } else { WHITE },
                    );
                    self.tile([192, 0, 8, 8], x + 180., r.y - 40., 5.)
                }
            }
        }
        for r in &g.spikes {
            for j in 0..4 {
                let x = r.x - cam + j as f32 * 20.;
                draw_rectangle(x, r.y + 23., 20., 5., RED);
                draw(
                    &self.tiles,
                    [153, 72, 5, 8],
                    x,
                    r.y - 4.,
                    4.,
                    color(0xff6879),
                )
            }
        }
        for &(a, b) in &g.keys {
            let x = a - cam;
            let y = b + (t * 4.).sin() * 5.;
            light(x, y, 69., GOLDEN);
            self.tile([56, 92, 8, 4], x - 32., y - 16., 8.);
            self.tile([88, 16, 7, 8], x + 24., y - 29., 2.)
        }
        for a in &g.heals {
            let y = g
                .tiles
                .iter()
                .find(|r| r.x + 120. == *a)
                .map_or(570., |r| r.y);
            let x = a - cam;
            light(x, y - 23., 52., ORANGE);
            self.tile([24, 96, 8, 8], x - 24., y - 48., 6.)
        }
        let gate = g.end - 96. - cam;
        let open = g.unlocked();
        light(gate, 524., 103., if open { GOLDEN } else { PURPLE });
        self.tile([72, 120, 8, 16], gate - 28., 458., 7.);
        if !open {
            self.tile([80, 120, 8, 16], gate - 28., 458., 7.)
        } else {
            self.tile([88, 16, 7, 8], gate - 15., 486., 5.)
        }
        for e in &g.foes {
            let x = e.x - cam;
            if !(-150.0..1430.).contains(&x) {
                continue;
            }
            let frame = (t * 7.) as u16 % 3;
            let (uv, z, bob) = match e.kind {
                Stalker => ([88 + zone as u16 * 24 + frame * 8, 120, 8, 8], 7., 0.),
                Wisp => (
                    [56 + ((t * 5.) as u16 % 2) * 8, 64, 8, 8],
                    6.,
                    17. + (t * 5.).sin() * 9.,
                ),
                Brute => ([160 + frame * 8, 128, 8, 8], 10., 0.),
                Boss => ([184 + frame * 8, 120, 8, 8], 16., 0.),
            };
            let top = e.y - z * 8. - bob;
            let wind = e.ai == AiState::Windup;
            if wind {
                light(x, e.y - 37., 100., RED);
                draw_circle_lines(x, e.y - 37., 29. + e.time * 67., 4., ORANGE)
            }
            draw(
                &self.tiles,
                uv,
                x - z * 4.,
                top,
                -e.face * z,
                if e.flash > 0. {
                    RED
                } else if wind {
                    ORANGE
                } else {
                    WHITE
                },
            );
            draw_rectangle(x - 34., top - 12., 68., 6., BLACK);
            draw_rectangle(
                x - 34.,
                top - 12.,
                68. * e.hp as f32 / e.max as f32,
                6.,
                color(0xf16a72),
            );
            if e.ai == AiState::Attack && !e.fire {
                for j in 1..=5 {
                    self.tile(
                        [32, 136, 8, 8],
                        x + e.face * j as f32 * if e.kind == Stalker { 16. } else { 26. } - 16.,
                        e.y - 50.,
                        4.,
                    )
                }
            }
        }
        for s in &g.shots {
            let x = s.x - cam;
            light(x, s.y, 42., if s.returned { SKYBLUE } else { RED });
            self.tile(
                if s.returned {
                    [32, 136, 8, 8]
                } else {
                    [64, 88, 8, 8]
                },
                x - 16.,
                s.y - 16.,
                4.,
            )
        }
        let p = &g.hero;
        let x = p.x - cam;
        let run = (t * 12.) as u16 % 8;
        let (row, col) = match p.state {
            Running => (0, run),
            Dashing => (4, run),
            Jumping => (6, if p.vy < -270. { 1 } else { 2 }),
            Falling => (6, if p.vy > 340. { 4 } else { 3 }),
            Attacking => (2, if p.cd > 0.27 { 2 } else { 1 }),
            Hurt => (6, 1),
            _ => (0, 0),
        };
        draw(
            &self.hero,
            [16 * col, 16 * (row + u16::from(p.face < 0.)), 16, 16],
            x - 32.,
            p.y - 64.,
            4.,
            if p.inv > 0. && ((t * 15.) as u32).is_multiple_of(2) {
                PINK
            } else {
                WHITE
            },
        );
        if p.state == Attacking {
            for j in 0..3 {
                self.tile(
                    [32, 136, 8, 8],
                    x + p.face * (41. + 27. * j as f32) - 12.,
                    p.y - 45.,
                    3.,
                )
            }
        }
        for &(a, b, l) in &g.fx {
            for j in 0..6 {
                let v = Vec2::from_angle(j as f32 * 1.047) * (0.5 - l) * 140.;
                self.tile([88, 16, 7, 8], a - cam + v.x, b + v.y, 2.)
            }
        }
        draw_rectangle(0., 0., 1280., 80., color(0x101028));
        draw_rectangle(0., 640., 1280., 80., color(0x101028));
        for j in 0..8 {
            draw(
                &self.tiles,
                [64, 88, 8, 8],
                22. + j as f32 * 31.,
                19.,
                4.,
                if j < p.hp { WHITE } else { DARKGRAY },
            )
        }
        draw_rectangle(29., 59., 238. * (1. - p.dash.max(0.) / 0.82), 4., SKYBLUE);
    }
}
#[test]
fn sheets() {
    for (bytes, size) in [(HERO, (160, 128)), (WORLD, (208, 152))] {
        let image = decode(bytes, size).expect("valid atlas");
        assert_eq!(image.bytes[3], 0);
        assert!(image.bytes.as_chunks::<4>().0.iter().any(|p| p[3] == 255))
    }
}
