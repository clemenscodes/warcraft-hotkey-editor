pub(super) struct BoardKey {
    pub(super) key_number: u32,
    pub(super) label: &'static str,
}

pub(super) static KEYBOARD_ROWS: &[&[BoardKey]] = &[
    &[
        BoardKey {
            key_number: 27,
            label: "Esc",
        },
        BoardKey {
            key_number: 112,
            label: "F1",
        },
        BoardKey {
            key_number: 113,
            label: "F2",
        },
        BoardKey {
            key_number: 114,
            label: "F3",
        },
        BoardKey {
            key_number: 115,
            label: "F4",
        },
        BoardKey {
            key_number: 116,
            label: "F5",
        },
        BoardKey {
            key_number: 117,
            label: "F6",
        },
        BoardKey {
            key_number: 118,
            label: "F7",
        },
        BoardKey {
            key_number: 119,
            label: "F8",
        },
        BoardKey {
            key_number: 120,
            label: "F9",
        },
        BoardKey {
            key_number: 121,
            label: "F10",
        },
        BoardKey {
            key_number: 122,
            label: "F11",
        },
        BoardKey {
            key_number: 123,
            label: "F12",
        },
    ],
    &[
        BoardKey {
            key_number: 192,
            label: "`",
        },
        BoardKey {
            key_number: 49,
            label: "1",
        },
        BoardKey {
            key_number: 50,
            label: "2",
        },
        BoardKey {
            key_number: 51,
            label: "3",
        },
        BoardKey {
            key_number: 52,
            label: "4",
        },
        BoardKey {
            key_number: 53,
            label: "5",
        },
        BoardKey {
            key_number: 54,
            label: "6",
        },
        BoardKey {
            key_number: 55,
            label: "7",
        },
        BoardKey {
            key_number: 56,
            label: "8",
        },
        BoardKey {
            key_number: 57,
            label: "9",
        },
        BoardKey {
            key_number: 48,
            label: "0",
        },
        BoardKey {
            key_number: 189,
            label: "-",
        },
        BoardKey {
            key_number: 187,
            label: "=",
        },
    ],
    &[
        BoardKey {
            key_number: 81,
            label: "Q",
        },
        BoardKey {
            key_number: 87,
            label: "W",
        },
        BoardKey {
            key_number: 69,
            label: "E",
        },
        BoardKey {
            key_number: 82,
            label: "R",
        },
        BoardKey {
            key_number: 84,
            label: "T",
        },
        BoardKey {
            key_number: 89,
            label: "Y",
        },
        BoardKey {
            key_number: 85,
            label: "U",
        },
        BoardKey {
            key_number: 73,
            label: "I",
        },
        BoardKey {
            key_number: 79,
            label: "O",
        },
        BoardKey {
            key_number: 80,
            label: "P",
        },
        BoardKey {
            key_number: 219,
            label: "[",
        },
        BoardKey {
            key_number: 221,
            label: "]",
        },
        BoardKey {
            key_number: 220,
            label: "\\",
        },
    ],
    &[
        BoardKey {
            key_number: 65,
            label: "A",
        },
        BoardKey {
            key_number: 83,
            label: "S",
        },
        BoardKey {
            key_number: 68,
            label: "D",
        },
        BoardKey {
            key_number: 70,
            label: "F",
        },
        BoardKey {
            key_number: 71,
            label: "G",
        },
        BoardKey {
            key_number: 72,
            label: "H",
        },
        BoardKey {
            key_number: 74,
            label: "J",
        },
        BoardKey {
            key_number: 75,
            label: "K",
        },
        BoardKey {
            key_number: 76,
            label: "L",
        },
        BoardKey {
            key_number: 186,
            label: ";",
        },
        BoardKey {
            key_number: 222,
            label: "'",
        },
    ],
    &[
        BoardKey {
            key_number: 90,
            label: "Z",
        },
        BoardKey {
            key_number: 88,
            label: "X",
        },
        BoardKey {
            key_number: 67,
            label: "C",
        },
        BoardKey {
            key_number: 86,
            label: "V",
        },
        BoardKey {
            key_number: 66,
            label: "B",
        },
        BoardKey {
            key_number: 78,
            label: "N",
        },
        BoardKey {
            key_number: 77,
            label: "M",
        },
        BoardKey {
            key_number: 188,
            label: ",",
        },
        BoardKey {
            key_number: 190,
            label: ".",
        },
        BoardKey {
            key_number: 191,
            label: "/",
        },
    ],
    &[
        BoardKey {
            key_number: 32,
            label: "Space",
        },
        BoardKey {
            key_number: 8,
            label: "Backspace",
        },
        BoardKey {
            key_number: 45,
            label: "Ins",
        },
        BoardKey {
            key_number: 46,
            label: "Del",
        },
        BoardKey {
            key_number: 36,
            label: "Home",
        },
        BoardKey {
            key_number: 35,
            label: "End",
        },
        BoardKey {
            key_number: 33,
            label: "PgUp",
        },
        BoardKey {
            key_number: 34,
            label: "PgDn",
        },
    ],
    &[
        BoardKey {
            key_number: 38,
            label: "↑",
        },
        BoardKey {
            key_number: 37,
            label: "←",
        },
        BoardKey {
            key_number: 40,
            label: "↓",
        },
        BoardKey {
            key_number: 39,
            label: "→",
        },
    ],
    &[
        BoardKey {
            key_number: 5,
            label: "Mouse4",
        },
        BoardKey {
            key_number: 6,
            label: "Mouse5",
        },
    ],
];

pub(super) static NUMPAD_ROWS: &[&[BoardKey]] = &[
    &[
        BoardKey {
            key_number: 103,
            label: "Num7",
        },
        BoardKey {
            key_number: 104,
            label: "Num8",
        },
        BoardKey {
            key_number: 105,
            label: "Num9",
        },
        BoardKey {
            key_number: 111,
            label: "Num/",
        },
    ],
    &[
        BoardKey {
            key_number: 100,
            label: "Num4",
        },
        BoardKey {
            key_number: 101,
            label: "Num5",
        },
        BoardKey {
            key_number: 102,
            label: "Num6",
        },
        BoardKey {
            key_number: 106,
            label: "Num*",
        },
    ],
    &[
        BoardKey {
            key_number: 97,
            label: "Num1",
        },
        BoardKey {
            key_number: 98,
            label: "Num2",
        },
        BoardKey {
            key_number: 99,
            label: "Num3",
        },
        BoardKey {
            key_number: 109,
            label: "Num-",
        },
    ],
    &[
        BoardKey {
            key_number: 96,
            label: "Num0",
        },
        BoardKey {
            key_number: 110,
            label: "Num.",
        },
        BoardKey {
            key_number: 107,
            label: "Num+",
        },
    ],
];
