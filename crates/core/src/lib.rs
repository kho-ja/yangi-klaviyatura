//! Yangi o'zbek alifbosi uchun konvertatsiya yadrosi.
//!
//! Birinchi qatlam — **aniq qoidalar**: tutuq belgisi bosilganda darhol
//! o'zgaradi (`o'` → `ö`, `g'` → `ğ`). So'z chegarasi kutilmaydi, lug'at
//! talab qilinmaydi. `sh`/`ch` va tutuq belgisiz yozuvlar bu qatlamda
//! emas — ular model qatlamining vazifasi (hali yo'q).
//!
//! Yadro OS'dan mustaqil: harfni qabul qiladi, platforma qatlami esa
//! [`Output`] ko'rinishidagi buyruqlarni bajaradi (Insert — qo'shish,
//! Replace — oldingi belgilarni o'chirib almashtirish).

/// Kirishdagi tutuq belgisining barcha qabul qilinadigan shakllari.
///
/// O'zbek matnida apostrof bir necha belgi bilan yoziladi (`'`, `ʼ`, `ʻ`,
/// `‘`, …) — barchasi bir xil ma'noda. Ro'yxat
/// `docs/research/uzbek-corpora.md` dan.
const TUTUQ_BELGISI: [char; 9] = [
    '\'',      // U+0027 apostrophe
    '\u{02BB}', // U+02BB turned comma ʻ (standart)
    '\u{02BC}', // U+02BC turned comma form ʼ
    '\u{2018}', // U+2018 left single quotation mark ‘
    '\u{2019}', // U+2019 right single quotation mark ’
    '\u{0060}', // U+0060 grave `
    '\u{00B4}', // U+00B4 acute ´
    '\u{201B}', // U+201B single high-reversed-9 quotation ‛
    '\u{2032}', // U+2032 prime ′
];

/// Konvertatsiya natijasi: platforma qatlami bajaradigan buyruq.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Output {
    /// Matn qo'shish.
    Insert(String),
    /// Oldingi `delete_before` ta belgini o'chirib, `text` bilan almashtirish.
    Replace { delete_before: usize, text: String },
}

impl Output {
    /// Buyruqni ekran matniga qo'llaydi.
    ///
    /// Ekran buferi — foydalanuvchi ko'rayotgan matn. Platforma qatlamida
    /// haqiqiy ekran o'rniga ishlatiladi (testlar, o'z-o'zini tekshirish).
    pub fn apply_to(&self, screen: &mut String) {
        match self {
            Output::Insert(text) => screen.push_str(text),
            Output::Replace {
                delete_before,
                text,
            } => {
                for _ in 0..*delete_before {
                    screen.pop();
                }
                screen.push_str(text);
            }
        }
    }
}

/// Aniq qoidalar bo'yicha konvertatsiya.
///
/// `push` har bir bosilgan belgini qabul qiladi. Belgi darhol chiqariladi
/// (kutilmaydi): tutuq belgisi `o`/`g` dan keyin kelganda oldingi belgini
/// almashtirish buyruği qaytariladi.
#[derive(Default)]
pub struct Converter {
    /// Oldingi belgi — agar u `o`/`O`/`g`/`G` bo'lsa va uning orasida
    /// boshqa hech narsa kelmagan bo'lsa.
    last: Option<char>,
}

impl Converter {
    pub fn new() -> Self {
        Self { last: None }
    }

    /// Bir belgini qayta ishladi. 0 yoki 1 ta buyruq qaytaradi.
    pub fn push(&mut self, ch: char) -> Vec<Output> {
        if TUTUQ_BELGISI.contains(&ch) {
            if let Some(mapped) = self.last.and_then(with_tutuq) {
                self.last = None;
                return vec![Output::Replace {
                    delete_before: 1,
                    text: mapped.to_string(),
                }];
            }
            // Tutuq belgisi o'z-o'zidan (masalan, inglizcha "don't") —
            // o'zbek matnida boshqa maqsadda uchramaydi, shuning uchun
            // faqat o'ngdagi `o`/`g` dan keyingi holatda konvertatsiya
            // qilamiz, qolgan joyda o'z joyida qoladi.
            self.last = None;
            return vec![Output::Insert(ch.to_string())];
        }

        self.last = if is_apostrophe_host(ch) { Some(ch) } else { None };
        vec![Output::Insert(ch.to_string())]
    }

    /// Kiritish tugagach chaqiriladi (bufedni yakuniy holatga keltirish uchun).
    pub fn flush(&mut self) {
        self.last = None;
    }

    /// Holatni tozalaydi — kursor ko'chirilganda yoki belgi o'chirilganda.
    ///
    /// Aks holda eski `o`/`g` eslab qoladi va foydalanuvchi keyin apostrof
    /// bosganda **noto'g'ri joyda** konvertatsiya bo'ladi.
    pub fn reset(&mut self) {
        self.last = None;
    }
}

/// Butun satrni konvertatsiya qiladi (test va offline o'lchash uchun).
pub fn process(input: &str) -> String {
    let mut converter = Converter::new();
    let mut buf: Vec<char> = Vec::new();
    for ch in input.chars() {
        for output in converter.push(ch) {
            match output {
                Output::Insert(text) => buf.extend(text.chars()),
                Output::Replace {
                    delete_before,
                    text,
                } => {
                    for _ in 0..delete_before {
                        buf.pop();
                    }
                    buf.extend(text.chars());
                }
            }
        }
    }
    converter.flush();
    buf.into_iter().collect()
}

/// Tutuq belgisi kelganda o'zgaradigan harflar (o'zbek lotinida apostrof
/// faqat `o` va `g` dan keyin keladi).
fn is_apostrophe_host(ch: char) -> bool {
    matches!(ch, 'o' | 'O' | 'g' | 'G')
}

/// `o'` → `ö`, `G'` → `Ğ` va h.k.
fn with_tutuq(ch: char) -> Option<char> {
    Some(match ch {
        'o' => 'ö',
        'O' => 'Ö',
        'g' => 'ğ',
        'G' => 'Ğ',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn o_with_tutuq_becomes_o_diaeresis() {
        assert_eq!(process("o'quvchi"), "öquvchi");
        assert_eq!(process("o'zbekiston"), "özbekiston");
        assert_eq!(process("o'yin"), "öyin");
    }

    #[test]
    fn uppercase_too() {
        assert_eq!(process("O'zbekiston"), "Özbekiston");
    }

    #[test]
    fn g_with_tutuq_becomes_g_breve() {
        assert_eq!(process("g'isht"), "ğisht");
        assert_eq!(process("G'oya"), "Ğoya");
    }

    #[test]
    fn all_tutuq_belgisi_shapes_accepted() {
        // U+0027, U+02BC, U+02BB — uchalasi ham kirishda qabul qilinadi.
        assert_eq!(process("o'z"), "öz");
        assert_eq!(process("o\u{02BC}z"), "öz");
        assert_eq!(process("o\u{02BB}z"), "öz");
        assert_eq!(process("g'oya"), "ğoya");
        assert_eq!(process("g\u{02BC}oya"), "ğoya");
    }

    #[test]
    fn no_conversion_without_tutuq_belgisi() {
        // Tutuq belgisiz yozuv — model qatlamining vazifasi, bu qatlam emas.
        assert_eq!(process("ozbek"), "ozbek");
        assert_eq!(process("soz"), "soz");
    }

    #[test]
    fn digraphs_untouched_here() {
        // sh/ch — shift-qoida yoki model qatlamida, aniq qoidalarda emas.
        assert_eq!(process("shahar"), "shahar");
        assert_eq!(process("shell"), "shell");
        assert_eq!(process("g'isht"), "ğisht");
    }

    #[test]
    fn apostrophe_not_after_o_or_g_stays() {
        assert_eq!(process("don't"), "don't");
        assert_eq!(process("o 'z"), "o 'z");
        // `o` dan keyin boshqa harf — almashtirish bo'lmaydi.
        assert_eq!(process("ox'"), "ox'");
    }

    #[test]
    fn consecutive_words() {
        assert_eq!(process("men o'qiyman"), "men öqiyman");
        assert_eq!(process("u g'oya aytdi"), "u ğoya aytdi");
    }
}
