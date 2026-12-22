use platformer::{game::*, ActorState, AiState};
#[test]
fn route() {
    let mut g = Game::new(0);
    let mut last = 0;
    for n in 0..60000 {
        let p = &g.hero;
        let x = p.x;
        let foe = g
            .foes
            .iter()
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()));
        let dx = foe.map_or(500., |e| e.x - x);
        let fighting = dx.abs() < 100. && foe.is_some_and(|e| (e.y - p.y).abs() < 80.);
        let leap = MAPS[g.room].chars().enumerate().any(|(j, c)| {
            let d = j as f32 * 240.
                + match c {
                    '_' => 60.,
                    '^' => 80.,
                    'u' => 0.,
                    _ => return false,
                }
                - x;
            (20.0..50.).contains(&d)
        });
        let dodge = foe.is_some_and(|e| {
            !e.fire && e.ai == AiState::Windup && e.time < 0.21 && dx.abs() < 138.
        });
        let key = g.keys.iter().any(|(a, _)| (-20.0..103.).contains(&(a - x)));
        let jump = p.grounded && (leap || dodge || key);
        let dir = if g.keys.iter().any(|(a, _)| *a < x - 42.) {
            -1.
        } else if fighting {
            if dx * p.face < 0. {
                dx.signum()
            } else {
                0.
            }
        } else {
            dx.signum()
        };
        g.tick(Input {
            dir,
            jump,
            held: true,
            push: fighting && p.cd <= 0.,
            enter: g.gate(),
            dash: false,
            fast_fall: false,
        });
        g.sounds.clear();
        if g.room != last {
            last = g.room;
            println!("room {last} tick {n}")
        }
        if g.won {
            println!("win {}s", n as f32 * T);
            return;
        }
        assert!(
            g.hero.hp > 0 && n < 59999,
            "room {} tick {n} at {x}, dx {dx}, hp {}",
            g.room,
            g.hero.hp
        )
    }
}
fn wait(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.tick(Input::default())
    }
}
#[test]
fn collision() {
    let mut g = Game::new(2);
    g.hero.y = 300.;
    g.hero.vy = 820.;
    wait(&mut g, 60);
    assert!(g.hero.grounded);
    assert_eq!(g.hero.y, 570.);
    g.hero.x = 464.;
    g.tick(Input {
        dir: 1.,
        ..Input::default()
    });
    assert_eq!(g.hero.x, 464.);
    g.hero.x = 530.;
    g.hero.y = 400.;
    g.hero.vy = 820.;
    wait(&mut g, 16);
    assert_eq!(g.hero.y, 485.);
    g.hero.x = -1e10;
    wait(&mut g, 1);
    assert_eq!(g.hero.x, 16.)
}
#[test]
fn windows() {
    for (grace, ok) in [(0.04, true), (0., false)] {
        let mut g = Game::new(0);
        g.hero.y = 490.;
        g.hero.grounded = false;
        g.hero.grace = grace;
        g.tick(Input {
            jump: true,
            held: true,
            ..Input::default()
        });
        assert_eq!(g.hero.vy < 0., ok)
    }
    let mut g = Game::new(0);
    g.hero.y = 568.;
    g.hero.vy = 200.;
    g.hero.grounded = false;
    g.tick(Input {
        jump: true,
        ..Input::default()
    });
    wait(&mut g, 3);
    assert_eq!(g.hero.state, ActorState::Jumping)
}
#[test]
fn combat() {
    let mut g = Game::new(0);
    g.hero.x = 460.;
    wait(&mut g, 1);
    assert_eq!(g.foes[0].ai, AiState::Chase);
    wait(&mut g, 80);
    assert_eq!(g.foes[0].ai, AiState::Windup);
    wait(&mut g, 80);
    assert_eq!(g.foes[0].ai, AiState::Recover);
    assert_eq!(g.hero.hp, LIFE - 1);
    wait(&mut g, 40);
    assert_eq!(g.hero.hp, LIFE - 1);
    let key = Input {
        push: true,
        ..Input::default()
    };
    for _ in 0..5 {
        g.tick(key)
    }
    assert_eq!(g.foes[0].hp, 2);
    g.hero.hp = 1;
    g.hero.x = 1080.;
    g.hero.inv = 0.;
    wait(&mut g, 1);
    assert_eq!(g.hero.state, ActorState::Dying);
    let t = g.clock;
    g.tick(key);
    assert_eq!(t, g.clock)
}
#[test]
fn checkpoint() {
    let mut g = Game::new(usize::MAX);
    assert_eq!(g.room, 0);
    g.hero.x = g.end - 70.;
    let key = Input {
        enter: true,
        ..Input::default()
    };
    g.tick(key);
    assert_eq!(g.room, 0);
    g.foes.clear();
    assert!(!g.gate());
    g.keys.clear();
    g.tick(key);
    assert_eq!(g.room, 1);
    assert_eq!(g.hero.x, 90.);
    assert_eq!(g.hero.hp, LIFE);
    g.fx.push((1., 1., 0.1));
    wait(&mut g, 20);
    assert!(g.fx.is_empty())
}

#[test]
fn reflection() {
    let mut g = Game::new(0);
    g.shots.push(Shot {
        returned: false,
        x: 145.,
        y: 534.,
        vx: -300.,
        vy: 0.,
    });
    g.tick(Input {
        push: true,
        ..Input::default()
    });
    assert!(g.shots[0].returned);
    wait(&mut g, 102);
    assert_eq!(g.hero.hp, LIFE);
    assert_eq!(g.foes.len(), 1);
    assert!(g.shots.is_empty())
}
#[test]
fn key_and_gate() {
    let mut g = Game::new(0);
    let (x, y) = g.keys[0];
    g.hero.x = x;
    g.hero.y = y + 98.;
    wait(&mut g, 2);
    assert!(!g.unlocked());
    g.tick(Input {
        jump: true,
        held: true,
        ..Input::default()
    });
    wait(&mut g, 14);
    assert!(g.unlocked());
    assert!(!Game::new(7).unlocked())
}

#[test]
fn fast_fall_lands() {
    let mut g = Game::new(0);
    g.hero.grounded = false;
    g.hero.y = 450.;
    g.tick(Input {
        fast_fall: true,
        ..Input::default()
    });
    assert!(g.hero.vy >= 650.);
    wait(&mut g, 23);
    assert!(g.hero.grounded);
    assert_eq!(g.hero.y, 570.);
}
