//! Daemon, TSF va sifat sinovlari bir xil katalogdan bir xil resurslarni tanlashi kerak.

use std::path::{Path, PathBuf};

use crate::{lexicon, Engine};

/// Model topilmasa ham CLI kutilgan fayl yo'llarini ko'rsata oladi.
#[derive(Debug)]
pub struct ResourcePaths {
    pub model: PathBuf,
    pub lexicon: PathBuf,
    reject: Option<PathBuf>,
    suffixes: Option<PathBuf>,
}

/// Kataloglarni tekshirishda lug'atni ochish shart emas.
pub fn find_model_path(dir: &Path) -> Option<PathBuf> {
    ["model.bin", "model.ykmm"]
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
}

impl ResourcePaths {
    pub fn discover(dir: &Path) -> Self {
        let reject = dir.join("english_reject.txt");
        let suffixes = ["suffixes.txt", "affixes.txt", "uz_UZ.aff"]
            .iter()
            .map(|name| dir.join(name))
            .find(|path| path.is_file())
            .or_else(|| {
                dir.parent()
                    .map(|p| p.join("data/uz_UZ.aff"))
                    .filter(|p| p.is_file())
            });
        Self {
            model: find_model_path(dir).unwrap_or_else(|| dir.join("model.bin")),
            lexicon: lexicon::find_lexicon_path(dir).unwrap_or_else(|| dir.join("lexicon.bin")),
            reject: reject.is_file().then_some(reject),
            suffixes,
        }
    }

    pub fn load(&self) -> Option<Engine> {
        let mut engine = Engine::new();
        engine
            .load_resources(
                &self.model,
                &self.lexicon,
                self.reject.as_deref(),
                self.suffixes.as_deref(),
            )
            .then_some(engine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ngram::{build_mapped, TrainCounter};
    use std::fs;

    #[test]
    fn mapped_package_and_legacy_files_share_discovery() {
        let dir = std::env::temp_dir().join(format!("yk-resources-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let binary = dir.join("model.bin");
        let mapped = dir.join("model.ykmm");
        assert!(find_model_path(&dir).is_none());
        assert!(ResourcePaths::discover(&dir).load().is_none());

        let mut counts = TrainCounter::new();
        counts.push_line(&["söz".into(), "iş".into()]);
        counts.save(&binary, 1, 1).unwrap();
        build_mapped(&binary, &mapped).unwrap();
        assert_eq!(find_model_path(&dir), Some(binary.clone()));
        fs::remove_file(binary).unwrap();
        assert!(ResourcePaths::discover(&dir).load().is_none());

        fs::write(dir.join("lexicon.txt"), "söz\niş\n").unwrap();
        fs::write(dir.join("affixes.txt"), "lar\n").unwrap();
        let paths = ResourcePaths::discover(&dir);
        assert_eq!(paths.model, mapped);
        assert_eq!(paths.lexicon, dir.join("lexicon.txt"));
        assert_eq!(paths.load().unwrap().resources_info(), (2, 1));

        let lexicon = dir.join("lexicon.bin");
        lexicon::write_binary_lexicon(&[("söz".to_owned(), 1)].into(), &lexicon).unwrap();
        fs::write(dir.join("suffixes.txt"), "lar\ndan\n").unwrap();
        let paths = ResourcePaths::discover(&dir);
        assert_eq!(paths.lexicon, lexicon);
        assert_eq!(paths.load().unwrap().resources_info(), (1, 2));
        fs::remove_dir_all(dir).unwrap();
    }
}
