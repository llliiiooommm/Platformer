use macroquad::audio::*;
use platformer::game::Event;
use std::f32::consts::TAU;
fn wave(index: usize) -> Vec<u8> {
    let music = index == 10;
    let n: u32 = if music {
        44100 * 12
    } else {
        [
            7000, 5000, 6000, 4000, 13000, 17000, 21000, 32000, 40000, 4000,
        ][index]
    };
    let mut data = b"RIFF".to_vec();
    data.extend((36 + n * 2).to_le_bytes());
    data.extend(b"WAVEfmt ");
    for v in [16u32, 65537, 44100, 88200, 1048578] {
        data.extend(v.to_le_bytes())
    }
    data.extend(b"data");
    data.extend((n * 2).to_le_bytes());
    for j in 0..n {
        let t = j as f32 / 44100.;
        let a = j as f32 / n as f32;
        let v = if music {
            let u = t % 0.375;
            let f = [293.66, 440., 587.33, 659.25, 698.46, 587.33, 440., 349.23]
                [(t / 0.375) as usize % 8];
            ((TAU * t * 73.5).sin() + (TAU * t * 110.).sin()) * 0.27
                + (TAU * u * f * if t > 6. { 1.5 } else { 1. }).sin()
                    * (u * 8.378).sin()
                    * (-u * 5.).exp()
        } else {
            let f = [260., 88., 180., 116., 90., 130., 660., 440., 150., 520.][index];
            let sweep = if matches!(index, 0 | 6 | 7) {
                0.42
            } else {
                -0.43
            };
            (TAU * t * f * (1. + sweep * a)).sin() * (1. - a).powi(2)
        };
        data.extend(
            ((v * 4800. * (t * 120.).min(1.) * ((1. - a) * 100.).min(1.)) as i16).to_le_bytes(),
        )
    }
    data
}
pub struct Audio(Vec<Option<Sound>>);
impl Audio {
    pub async fn new() -> Self {
        let mut v = vec![];
        for i in 0..=10 {
            let sound = load_sound_from_bytes(&wave(i))
                .await
                .map_err(|e| eprintln!("Sound {i}: {e}"))
                .ok();
            if i == 10 {
                if let Some(s) = &sound {
                    play_sound(
                        s,
                        PlaySoundParams {
                            looped: true,
                            volume: 0.,
                        },
                    )
                }
            }
            v.push(sound)
        }
        Self(v)
    }
    pub fn play(&self, events: &mut Vec<Event>, vol: [u8; 3], paused: bool) {
        let [a, b, c] = vol.map(|v| v as f32 / 10.);
        if let Some(s) = &self.0[10] {
            set_sound_volume(s, a * b * if paused { 0.25 } else { 1. })
        }
        for ev in events.drain(..) {
            if let Some(s) = &self.0[ev as usize] {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: false,
                        volume: a * c,
                    },
                )
            }
        }
    }
}
#[test]
fn wav() {
    for i in 0..=10 {
        let w = wave(i);
        assert_eq!(
            w.len(),
            44 + u32::from_le_bytes(w[40..44].try_into().expect("size")) as usize
        )
    }
}
