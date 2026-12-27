use warcraft_core_key::KeyCode;

pub(crate) struct BrowserKeyEvent<'a> {
    key: &'a str,
    code: &'a str,
}

impl<'a> From<(&'a str, &'a str)> for BrowserKeyEvent<'a> {
    fn from((key, code): (&'a str, &'a str)) -> Self {
        Self { key, code }
    }
}

impl<'a> BrowserKeyEvent<'a> {
    pub(crate) fn key_code(&self) -> Option<KeyCode> {
        let raw_code = self.raw_code()?;
        KeyCode::try_from(raw_code).ok()
    }

    pub(crate) fn pick_among(&self, candidates: &[KeyCode]) -> Option<KeyCode> {
        let icon = self.key_code()?;
        if candidates.contains(&icon) {
            Some(icon)
        } else {
            None
        }
    }

    fn raw_code(&self) -> Option<u32> {
        if self.key.len() == 1 {
            let first_character = self.key.chars().next()?;
            if first_character.is_ascii_alphabetic() {
                let upper_character = first_character.to_ascii_uppercase();
                return Some(u32::from(upper_character));
            }
            if first_character.is_ascii_digit() {
                return Some(u32::from(first_character));
            }
            match first_character {
                ' ' => return Some(32),
                '`' => return Some(192),
                '-' => return Some(189),
                '=' => return Some(187),
                '[' => return Some(219),
                ']' => return Some(221),
                '\\' => return Some(220),
                ';' => return Some(186),
                '\'' => return Some(222),
                ',' => return Some(188),
                '.' => return Some(190),
                '/' => return Some(191),
                _ => {}
            }
        }
        match self.key {
            "Tab" => Some(9),
            "Backspace" => Some(8),
            "Enter" => Some(13),
            "Escape" => Some(27),
            "Insert" => Some(45),
            "Delete" => Some(46),
            "Home" => Some(36),
            "End" => Some(35),
            "PageUp" => Some(33),
            "PageDown" => Some(34),
            "ArrowLeft" => Some(37),
            "ArrowUp" => Some(38),
            "ArrowRight" => Some(39),
            "ArrowDown" => Some(40),
            " " => Some(32),
            _ => {
                if let Some(digits) = self.key.strip_prefix('F')
                    && let Ok(text) = digits.parse::<u32>()
                    && (1..=12).contains(&text)
                {
                    return Some(111 + text);
                }
                if let Some(suffix) = self.code.strip_prefix("Numpad")
                    && let Ok(text) = suffix.parse::<u32>()
                    && text <= 9
                {
                    return Some(96 + text);
                }
                None
            }
        }
    }
}
