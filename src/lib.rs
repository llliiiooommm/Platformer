//! Pure rules used by the game and covered by tests. Rendering lives in `main.rs`.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
}

pub fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

pub fn clamp_dt(dt: f32) -> f32 {
    dt.clamp(0.0, 0.05)
}
pub fn approach(value: f32, target: f32, amount: f32) -> f32 {
    if value < target {
        (value + amount).min(target)
    } else {
        (value - amount).max(target)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActorState {
    Idle,
    Running,
    Dashing,
    Jumping,
    Falling,
    Attacking,
    Hurt,
    Dying,
    Respawning,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyKind {
    Stalker,
    Wisp,
    Brute,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AiState {
    Idle,
    Chase,
    Windup,
    Attack,
    Recover,
    Hurt,
    Dead,
}

pub fn can_attack(state: ActorState, cooldown: f32) -> bool {
    !matches!(
        state,
        ActorState::Dying | ActorState::Respawning | ActorState::Hurt
    ) && cooldown <= 0.0
}

pub fn damage_health(health: &mut i32, invulnerability: &mut f32, damage: i32) -> bool {
    if *invulnerability > 0.0 || *health <= 0 {
        return false;
    }
    *health = (*health - damage).max(0);
    *invulnerability = 0.65;
    true
}

pub fn bounded_volume(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collision_floor() {
        assert!(overlaps(
            Rect::new(0., 10., 10., 10.),
            Rect::new(0., 15., 20., 10.)
        ));
    }
    #[test]
    fn wall_collision() {
        assert!(!overlaps(
            Rect::new(0., 0., 9., 9.),
            Rect::new(10., 0., 5., 9.)
        ));
    }
    #[test]
    fn platform_top() {
        assert!(overlaps(
            Rect::new(10., 90., 12., 12.),
            Rect::new(0., 100., 80., 16.)
        ));
    }
    #[test]
    fn dt_is_safe() {
        assert_eq!(clamp_dt(4.0), 0.05);
        assert_eq!(clamp_dt(-1.), 0.);
    }
    #[test]
    fn approach_is_bounded() {
        assert_eq!(approach(0., 10., 3.), 3.);
        assert_eq!(approach(10., 0., 20.), 0.);
    }
    #[test]
    fn damage_and_iframes() {
        let mut h = 5;
        let mut i = 0.;
        assert!(damage_health(&mut h, &mut i, 2));
        assert_eq!(h, 3);
        assert!(!damage_health(&mut h, &mut i, 2));
    }
    #[test]
    fn death_disables_attack() {
        assert!(!can_attack(ActorState::Dying, 0.));
        assert!(can_attack(ActorState::Idle, 0.));
    }
    #[test]
    fn cooldown() {
        assert!(!can_attack(ActorState::Idle, 0.1));
    }
    #[test]
    fn volume() {
        assert_eq!(bounded_volume(2.), 1.);
        assert_eq!(bounded_volume(-1.), 0.);
    }
    #[test]
    fn enemy_states_are_distinct() {
        assert_ne!(AiState::Chase, AiState::Windup);
    }
}

pub mod game;
