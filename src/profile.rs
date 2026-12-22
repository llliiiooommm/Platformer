use std::{
    env, fs, io,
    path::{Path, PathBuf},
};
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Profile {
    pub ru: bool,
    pub full: bool,
    pub vol: [u8; 3],
    pub cp: Option<usize>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            ru: true,
            full: false,
            vol: [7, 5, 8],
            cp: None,
        }
    }
}
pub fn path() -> Option<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share")))
        .filter(|p| p.is_absolute())
        .map(|p| p.join("deep-night/v1"))
}
impl Profile {
    fn parse(s: &str) -> Option<Self> {
        let a: Vec<_> = s.split_whitespace().collect();
        let ["v1", r, f, m, b, e, c] = a[..] else {
            return None;
        };
        let vol = |v: &str| v.parse::<i32>().ok().map(|x| x.clamp(0, 10) as u8);
        let cp = if c == "-" {
            None
        } else {
            Some(
                c.parse()
                    .ok()
                    .filter(|n: &usize| *n < platformer::game::MAPS.len())?,
            )
        };
        Some(Self {
            ru: r.parse().ok()?,
            full: f.parse().ok()?,
            vol: [vol(m)?, vol(b)?, vol(e)?],
            cp,
        })
    }
    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(s) => Self::parse(&s).unwrap_or_else(|| {
                eprintln!("Invalid profile: {}", path.display());
                Self::default()
            }),
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("{e}")
                }
                Self::default()
            }
        }
    }
    pub fn store(self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let [m, b, e] = self.vol;
        fs::write(
            &tmp,
            format!(
                "v1 {} {} {m} {b} {e} {}",
                self.ru,
                self.full,
                self.cp.map_or_else(|| "-".into(), |n| n.to_string())
            ),
        )?;
        fs::rename(tmp, path)
    }
}
#[test]
fn profile_io() -> io::Result<()> {
    let p = env::temp_dir().join(format!("night-test-{}", std::process::id()));
    assert_eq!(Profile::load(&p), Profile::default());
    let a = Profile {
        ru: false,
        full: true,
        cp: Some(6),
        vol: [0, 9, 10],
    };
    a.store(&p)?;
    assert_eq!(Profile::load(&p), a);
    for s in ["", "?!", "v1 false true 1 1 1 8"] {
        fs::write(&p, s)?;
        assert_eq!(Profile::load(&p), Profile::default())
    }
    assert_eq!(
        Profile::parse("v1 true false -3 14 0 -")
            .expect("valid")
            .vol,
        [0, 10, 0]
    );
    fs::remove_file(p)
}
