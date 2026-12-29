use hotkey_editor_application::key::KeyCode;

pub(crate) struct BrowserKeyEvent<'frame> {
    key: &'frame str,
    code: &'frame str,
}

impl<'frame> From<(&'frame str, &'frame str)> for BrowserKeyEvent<'frame> {
    fn from((key, code): (&'frame str, &'frame str)) -> Self {
        Self { key, code }
    }
}

impl<'frame> BrowserKeyEvent<'frame> {
    pub(crate) fn key_code(&self) -> Option<KeyCode> {
        let raw_code = self.raw_code()?;
        let key_code = KeyCode::try_from(raw_code);
        Some(key_code.expect("every key of the browser has a key code"))
    }

    pub(crate) fn resolve_candidate(&self, candidates: &[KeyCode]) -> Option<KeyCode> {
        let icon = self.key_code()?;
        if candidates.contains(&icon) {
            Some(icon)
        } else {
            None
        }
    }

    fn raw_code(&self) -> Option<u32> {
        let mut characters = self.key.chars();
        if let (Some(first_character), None) = (characters.next(), characters.next()) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn every_key_of_the_board_has_its_code() {
        let expectations = [
            ("a", "KeyA", Some(65)),
            ("7", "Digit7", Some(55)),
            (" ", "Space", Some(32)),
            ("`", "Backquote", Some(192)),
            ("-", "Minus", Some(189)),
            ("=", "Equal", Some(187)),
            ("[", "BracketLeft", Some(219)),
            ("]", "BracketRight", Some(221)),
            (r"\", "Backslash", Some(220)),
            (";", "Semicolon", Some(186)),
            ("'", "Quote", Some(222)),
            (",", "Comma", Some(188)),
            (".", "Period", Some(190)),
            ("/", "Slash", Some(191)),
            ("*", "Digit8", None),
            ("Tab", "Tab", Some(9)),
            ("Backspace", "Backspace", Some(8)),
            ("Enter", "Enter", Some(13)),
            ("Escape", "Escape", Some(27)),
            ("Insert", "Insert", Some(45)),
            ("Delete", "Delete", Some(46)),
            ("Home", "Home", Some(36)),
            ("End", "End", Some(35)),
            ("PageUp", "PageUp", Some(33)),
            ("PageDown", "PageDown", Some(34)),
            ("ArrowLeft", "ArrowLeft", Some(37)),
            ("ArrowUp", "ArrowUp", Some(38)),
            ("ArrowRight", "ArrowRight", Some(39)),
            ("ArrowDown", "ArrowDown", Some(40)),
            ("F5", "F5", Some(116)),
            ("F13", "F13", None),
            ("Clear", "Numpad5", Some(101)),
            ("Shift", "ShiftLeft", None),
        ];

        let raw_codes = expectations
            .map(|(key, code, _)| BrowserKeyEvent::from((key, code)).raw_code());

        assert_eq!(raw_codes, expectations.map(|(_, _, raw_code)| raw_code));
    }

    #[wasm_bindgen_test]
    fn only_a_candidate_is_picked() {
        let candidates: Vec<KeyCode> = [65, 66].into_iter().flat_map(KeyCode::try_from).collect();

        let codes = [("a", "KeyA"), ("c", "KeyC"), ("Shift", "ShiftLeft")]
            .map(|event| BrowserKeyEvent::from(event).resolve_candidate(&candidates));

        assert_eq!(codes, [candidates.first().copied(), None, None]);
    }
}
