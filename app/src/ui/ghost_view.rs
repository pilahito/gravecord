#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum View {
    Quiet,
    #[default]
    Normal,
    Quick,
    Detail,
}
impl View {
    pub(super) const ALL: [(Self, &'static str, &'static str); 4] = [
        (Self::Quiet, "quiet", "Sigilo"),
        (Self::Normal, "normal", "Humano"),
        (Self::Quick, "quick", "Rápido"),
        (Self::Detail, "detail", "Potente"),
    ];
    pub(super) fn layout(self) -> (usize, f32, &'static str) {
        match self {
            Self::Quiet => (0, 306., "Solo contadores · Sin nombres"),
            Self::Normal => (2, 324., "Manual · CAPTCHA si Discord lo pide"),
            Self::Quick => (4, 324., "Lista compacta · Vídeos primero"),
            Self::Detail => (4, 356., "Detalle · Progreso y objetivo"),
        }
    }
    fn parse(s: &str) -> Self {
        Self::ALL
            .iter()
            .find(|x| x.1 == s.trim())
            .map(|x| x.0)
            .unwrap_or_default()
    }
    pub(super) fn load(dir: Option<std::path::PathBuf>) -> Self {
        dir.and_then(|d| std::fs::read_to_string(d.join("ghostquest-view.txt")).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    pub(super) fn save(self, dir: Option<std::path::PathBuf>) -> bool {
        let Some(dir) = dir else {
            return false;
        };
        let Some(key) = Self::ALL.iter().find(|x| x.0 == self).map(|x| x.1) else {
            return false;
        };
        std::fs::write(dir.join("ghostquest-view.txt"), key).is_ok()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_view() {
        assert!(View::parse("invalid") == View::Normal);
    }
    #[test]
    fn privacy() {
        assert_eq!(View::Quiet.layout().0, 0);
    }
    #[test]
    fn roundtrip() {
        let d = std::env::temp_dir().join(format!("gq-view-{}", std::process::id()));
        std::fs::create_dir(&d).unwrap();
        for (v, _, _) in View::ALL {
            assert!(v.save(Some(d.clone())));
            assert!(View::load(Some(d.clone())) == v);
        }
        std::fs::remove_file(d.join("ghostquest-view.txt")).unwrap();
        std::fs::remove_dir(d).unwrap();
    }
}
