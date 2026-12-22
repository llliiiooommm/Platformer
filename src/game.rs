use crate::{ActorState::*, AiState::*, EnemyKind::*, *};
pub const T: f32 = 1. / 120.;
pub const LIFE: i32 = 8;
// Each symbol spans 240 units. k = moon key, X = final keeper.
pub const MAPS: [&str; 8] = [
    "..s.^.+uk.ds..",
    "..u.k._.w.d.+.s.k.",
    "..u.sk.u.k.d_..b.+d.",
    "..w.+_..uk.b.d.^.k..",
    "..b.+uk._.s.u.w.k.d.+.d.",
    "..uk.w._.d.s.+u.k.^.b.d._.k.",
    "..s.uk._.b.+d.w.^.u.k.u.s.d_..kd.",
    "....X.",
];
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub dir: f32,
    pub jump: bool,
    pub held: bool,
    pub fast_fall: bool,
    pub push: bool,
    pub dash: bool,
    pub enter: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Jump,
    Land,
    Swing,
    Hit,
    Hurt,
    Kill,
    Heal,
    Gate,
    Die,
    Menu,
}
pub struct Hero {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub hp: i32,
    pub state: ActorState,
    pub inv: f32,
    pub grounded: bool,
    pub cd: f32,
    pub dash: f32,
    pub grace: f32,
    pub buffer: f32,
}
impl Hero {
    pub fn body(&self) -> Rect {
        Rect::new(self.x - 16., self.y - 60., 32., 60.)
    }
    fn hurt(&mut self, n: i32, sounds: &mut Vec<Event>) {
        if damage_health(&mut self.hp, &mut self.inv, n) {
            self.cd = 0.2;
            sounds.push(Event::Hurt);
            self.state = ActorState::Hurt;
        }
    }
    fn motion(&mut self, i: Input, tiles: &[Rect], end: f32, sounds: &mut Vec<Event>) {
        self.inv -= T;
        self.cd -= T;
        self.dash -= T;
        self.buffer -= T;
        self.grace -= T;
        if self.grounded {
            self.grace = 0.09
        }
        if i.jump {
            self.buffer = 0.12
        }
        if i.dir != 0. && self.dash < 0.68 {
            self.face = i.dir;
        }
        if i.dash && self.dash <= 0. && self.inv < 0.5 {
            self.dash = 0.82;
            self.inv = 0.18;
            self.cd = 0.16;
        }
        let rushing = self.dash > 0.68;
        self.vx = if rushing {
            680. * self.face
        } else {
            approach(self.vx, i.dir * 265., 2300. * T)
        };
        if self.buffer > 0. && self.grace > 0. {
            self.vy = -660.;
            self.grace = 0.;
            self.buffer = 0.;
            sounds.push(Event::Jump)
        }
        if !i.held {
            self.vy = self.vy.max(-300.)
        }
        if i.fast_fall && !self.grounded && self.vy >= 0. {
            self.vy = self.vy.max(650.);
        }
        self.vy = (self.vy + 1550. * T).min(820.);
        self.x = (self.x + self.vx * T).clamp(16., end - 16.);
        for r in tiles {
            if overlaps(self.body(), *r) {
                self.x = if self.vx > 0. {
                    r.x - 16.
                } else {
                    r.x + r.w + 16.
                };
                self.vx = 0.;
            }
        }
        let was = self.grounded;
        self.grounded = false;
        self.y += self.vy * T;
        for r in tiles {
            if overlaps(self.body(), *r) {
                if self.vy >= 0. {
                    self.y = r.y;
                    self.grounded = true;
                    if !was {
                        sounds.push(Event::Land)
                    }
                } else {
                    self.y = r.y + r.h + 60.
                }
                self.vy = 0.;
            }
        }
        self.state = if rushing {
            Dashing
        } else if self.inv > 0.50 {
            ActorState::Hurt
        } else if self.cd > 0.20 {
            Attacking
        } else if self.vy < 0. {
            Jumping
        } else if !self.grounded {
            Falling
        } else if self.vx.abs() > 1. {
            Running
        } else {
            ActorState::Idle
        };
    }
}
pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub left: f32,
    pub right: f32,
    pub kind: EnemyKind,
    pub hp: i32,
    pub max: i32,
    pub ai: AiState,
    pub time: f32,
    pub fire: bool,
    pub flash: f32,
    pub face: f32,
}
pub struct Shot {
    pub returned: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}
pub struct Game {
    pub room: usize,
    pub hero: Hero,
    pub tiles: Vec<Rect>,
    pub foes: Vec<Enemy>,
    pub spikes: Vec<Rect>,
    pub keys: Vec<(f32, f32)>,
    pub heals: Vec<f32>,
    pub shots: Vec<Shot>,
    pub fx: Vec<(f32, f32, f32)>,
    pub sounds: Vec<Event>,
    pub clock: f32,
    pub end: f32,
    pub cam: f32,
    pub won: bool,
}
impl Game {
    pub fn new(room: usize) -> Self {
        let room = if room < MAPS.len() { room } else { 0 };
        let map = MAPS[room];
        let mut g = Self {
            room,
            hero: Hero {
                x: 90.,
                y: 570.,
                vx: 0.,
                vy: 0.,
                face: 1.,
                hp: LIFE,
                state: Respawning,
                inv: 0.,
                grounded: true,
                cd: 0.,
                dash: 0.,
                grace: 0.,
                buffer: 0.,
            },
            tiles: vec![],
            foes: vec![],
            spikes: vec![],
            keys: vec![],
            heals: vec![],
            shots: vec![],
            fx: vec![],
            sounds: vec![],
            clock: 0.,
            end: map.len() as f32 * 240.,
            cam: 0.,
            won: false,
        };
        let mut y = 570.;
        for (j, c) in map.chars().enumerate() {
            let x = j as f32 * 240.;
            match c {
                'u' => y -= 85.,
                'd' => y += 85.,
                '_' => {
                    g.tiles.push(Rect::new(x, y, 60., 300.));
                    g.tiles.push(Rect::new(x + 180., y, 60., 300.));
                    continue;
                }
                '^' => g.spikes.push(Rect::new(x + 80., y - 28., 80., 28.)),
                'k' => g.keys.push((x + 120., y - 98.)),
                '+' => g.heals.push(x + 120.),
                's' | 'w' | 'b' | 'X' => {
                    let (kind, hp) = match c {
                        's' => (Stalker, 3),
                        'w' => (Wisp, 3),
                        'b' => (Brute, 6),
                        _ => (Boss, 22),
                    };
                    g.foes.push(Enemy {
                        x: x + 120.,
                        y,
                        left: x + 28.,
                        right: x + 212.,
                        kind,
                        hp,
                        max: hp,
                        ai: AiState::Idle,
                        time: 0.,
                        fire: false,
                        flash: 0.,
                        face: -1.,
                    });
                }
                _ => {}
            }
            g.tiles.push(Rect::new(x, y, 240., 300.));
        }
        for e in &mut g.foes {
            for r in g.tiles.iter().rev() {
                if r.y == e.y && r.x + r.w == e.left - 28. {
                    e.left = r.x + 28.;
                }
            }
            for r in &g.tiles {
                if r.y == e.y && r.x == e.right + 28. {
                    e.right = r.x + r.w - 28.;
                }
            }
        }
        g
    }
    pub fn unlocked(&self) -> bool {
        self.keys.is_empty() && !self.foes.iter().any(|e| e.kind == Boss)
    }
    pub fn gate(&self) -> bool {
        self.unlocked() && self.hero.x > self.end - 145. && self.hero.grounded
    }
    pub fn tick(&mut self, i: Input) {
        if self.won || self.hero.hp <= 0 {
            return;
        }
        self.clock += T;
        if i.enter && self.gate() {
            if self.room + 1 == MAPS.len() {
                self.won = true
            } else {
                *self = Self::new(self.room + 1)
            }
            self.sounds.push(Event::Gate);
            return;
        }
        let p = &mut self.hero;
        p.motion(i, &self.tiles, self.end, &mut self.sounds);
        self.cam += ((p.x - 450.).clamp(0., self.end - 1280.) - self.cam) * T * 7.;
        self.fx.retain_mut(|f| {
            f.2 -= T;
            f.2 > 0.
        });
        for r in &self.spikes {
            if overlaps(p.body(), *r) {
                p.hurt(2, &mut self.sounds)
            }
        }
        if p.y > 740. {
            p.hp = 0;
        }
        self.keys.retain(|&(x, y)| {
            if overlaps(p.body(), Rect::new(x - 24., y - 18., 48., 36.)) {
                self.fx.push((x, y, 0.48));
                self.sounds.push(Event::Gate);
                false
            } else {
                true
            }
        });
        self.heals.retain(|x| {
            if (p.x - x).abs() < 30. && p.hp < LIFE && p.grounded && p.hp > 0 {
                p.hp = (p.hp + 3).min(LIFE);
                self.sounds.push(Event::Heal);
                self.fx.push((*x, p.y - 40., 0.5));
                false
            } else {
                true
            }
        });
        let push = p.hp > 0 && i.push && can_attack(p.state, p.cd);
        if push {
            p.cd = 0.39;
            p.state = Attacking;
            self.sounds.push(Event::Swing)
        }
        // The first part of the push also turns incoming shots into friendly ones.
        if p.state == Attacking {
            for shot in &mut self.shots {
                if !shot.returned
                    && ((shot.x - p.x) * p.face).abs() < 112.
                    && (shot.y - p.y + 35.).abs() < 54.
                {
                    shot.returned = true;
                    shot.vx = 540. * p.face;
                    shot.vy = 0.;
                    self.sounds.push(Event::Hit);
                    self.fx.push((shot.x, shot.y, 0.3));
                }
            }
        }
        for e in &mut self.foes {
            let dx = p.x - e.x;
            let dy = p.y - e.y;
            let near = dx.abs();
            e.time -= T;
            e.flash -= T;
            let visible = !self.tiles.iter().any(|r| {
                r.x < p.x.max(e.x) && r.x + r.w > p.x.min(e.x) && r.y <= p.y.max(e.y) - 35.
            });
            if push && visible && near < 115. && dx * p.face < 23. && dy.abs() < 75. {
                e.hp -= 1;
                if e.kind != Boss {
                    let push = if e.kind == Brute { 10. } else { 34. };
                    e.x = (e.x + p.face * push).clamp(e.left, e.right);
                }
                e.flash = 0.13;
                self.fx.push((e.x, e.y - 40., 0.25));
                self.sounds
                    .push(if e.hp == 0 { Event::Kill } else { Event::Hit });
                if e.hp == 0 {
                    e.ai = Dead;
                    continue;
                }
            }
            let boss = e.kind == Boss;
            let heavy = boss || e.kind == Brute;
            let radius = if heavy { 135. } else { 83. };
            let rage = boss && e.hp <= 11;
            match e.ai {
                Windup if e.time <= 0. => {
                    e.ai = Attack;
                    e.time = 0.15;
                    if e.fire {
                        let len = dx.hypot(dy).max(1.);
                        for spread in -1..=1 {
                            if spread == 0 || rage {
                                self.shots.push(Shot {
                                    returned: false,
                                    x: e.x,
                                    y: e.y - 36.,
                                    vx: 320. * dx / len,
                                    vy: 320. * dy / len + spread as f32 * 105.,
                                })
                            }
                        }
                    } else if visible && near < radius && dy.abs() < 76. && dx * e.face >= -16. {
                        p.hurt(if heavy { 2 } else { 1 }, &mut self.sounds)
                    }
                }
                Attack if e.time <= 0. => {
                    e.ai = Recover;
                    e.time = if rage { 0.58 } else { 1.05 }
                }
                Recover if e.time <= 0. => e.ai = Chase,
                AiState::Idle | Chase => {
                    e.face = if dx < 0. { -1. } else { 1. };
                    if !visible || near > if boss { 1100. } else { 460. } {
                        e.ai = AiState::Idle;
                        continue;
                    }
                    e.fire = e.kind == Wisp || (boss && near > 150.);
                    if e.fire || (near < radius - 20. && dy.abs() < 75.) {
                        e.ai = Windup;
                        e.time = if heavy && !rage { 0.8 } else { 0.46 }
                    } else {
                        e.ai = Chase;
                        e.x = (e.x + e.face * T * if heavy { 70. } else { 130. })
                            .clamp(e.left, e.right)
                    }
                }
                _ => {}
            }
        }

        self.shots.retain_mut(|s| {
            s.x += s.vx * T;
            s.y += s.vy * T;
            let a = Rect::new(s.x - 9., s.y - 9., 18., 18.);
            if s.returned {
                if let Some(e) = self
                    .foes
                    .iter_mut()
                    .find(|e| e.hp > 0 && (e.x - s.x).abs() < 28. && (e.y - 36. - s.y).abs() < 44.)
                {
                    e.hp -= 3;
                    e.flash = 0.2;
                    self.fx.push((s.x, s.y, 0.5));
                    self.sounds
                        .push(if e.hp <= 0 { Event::Kill } else { Event::Hit });
                    return false;
                }
            } else if overlaps(a, p.body()) {
                p.hurt(1, &mut self.sounds);
                return false;
            }
            s.x > 0.
                && s.x < self.end
                && s.y > 0.
                && s.y < 720.
                && !self.tiles.iter().any(|r| overlaps(a, *r))
        });
        self.foes.retain(|e| e.hp > 0);
        if p.hp == 0 {
            p.state = Dying;
            self.sounds.push(Event::Die)
        }
    }
}
