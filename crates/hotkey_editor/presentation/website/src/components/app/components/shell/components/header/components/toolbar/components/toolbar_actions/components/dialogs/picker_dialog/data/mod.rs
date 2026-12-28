pub(super) struct BoardKey {
    pub(super) virtual_key: u32,
    pub(super) label: &'static str,
}

pub(super) static KEYBOARD_ROWS: &[&[BoardKey]] = &[
    &[
        BoardKey {
            virtual_key: 27,
            label: "Esc",
        },
        BoardKey {
            virtual_key: 112,
            label: "F1",
        },
        BoardKey {
            virtual_key: 113,
            label: "F2",
        },
        BoardKey {
            virtual_key: 114,
            label: "F3",
        },
        BoardKey {
            virtual_key: 115,
            label: "F4",
        },
        BoardKey {
            virtual_key: 116,
            label: "F5",
        },
        BoardKey {
            virtual_key: 117,
            label: "F6",
        },
        BoardKey {
            virtual_key: 118,
            label: "F7",
        },
        BoardKey {
            virtual_key: 119,
            label: "F8",
        },
        BoardKey {
            virtual_key: 120,
            label: "F9",
        },
        BoardKey {
            virtual_key: 121,
            label: "F10",
        },
        BoardKey {
            virtual_key: 122,
            label: "F11",
        },
        BoardKey {
            virtual_key: 123,
            label: "F12",
        },
    ],
    &[
        BoardKey {
            virtual_key: 192,
            label: "`",
        },
        BoardKey {
            virtual_key: 49,
            label: "1",
        },
        BoardKey {
            virtual_key: 50,
            label: "2",
        },
        BoardKey {
            virtual_key: 51,
            label: "3",
        },
        BoardKey {
            virtual_key: 52,
            label: "4",
        },
        BoardKey {
            virtual_key: 53,
            label: "5",
        },
        BoardKey {
            virtual_key: 54,
            label: "6",
        },
        BoardKey {
            virtual_key: 55,
            label: "7",
        },
        BoardKey {
            virtual_key: 56,
            label: "8",
        },
        BoardKey {
            virtual_key: 57,
            label: "9",
        },
        BoardKey {
            virtual_key: 48,
            label: "0",
        },
        BoardKey {
            virtual_key: 189,
            label: "-",
        },
        BoardKey {
            virtual_key: 187,
            label: "=",
        },
    ],
    &[
        BoardKey {
            virtual_key: 81,
            label: "Q",
        },
        BoardKey {
            virtual_key: 87,
            label: "W",
        },
        BoardKey {
            virtual_key: 69,
            label: "E",
        },
        BoardKey {
            virtual_key: 82,
            label: "R",
        },
        BoardKey {
            virtual_key: 84,
            label: "T",
        },
        BoardKey {
            virtual_key: 89,
            label: "Y",
        },
        BoardKey {
            virtual_key: 85,
            label: "U",
        },
        BoardKey {
            virtual_key: 73,
            label: "I",
        },
        BoardKey {
            virtual_key: 79,
            label: "O",
        },
        BoardKey {
            virtual_key: 80,
            label: "P",
        },
        BoardKey {
            virtual_key: 219,
            label: "[",
        },
        BoardKey {
            virtual_key: 221,
            label: "]",
        },
        BoardKey {
            virtual_key: 220,
            label: "\\",
        },
    ],
    &[
        BoardKey {
            virtual_key: 65,
            label: "A",
        },
        BoardKey {
            virtual_key: 83,
            label: "S",
        },
        BoardKey {
            virtual_key: 68,
            label: "D",
        },
        BoardKey {
            virtual_key: 70,
            label: "F",
        },
        BoardKey {
            virtual_key: 71,
            label: "G",
        },
        BoardKey {
            virtual_key: 72,
            label: "H",
        },
        BoardKey {
            virtual_key: 74,
            label: "J",
        },
        BoardKey {
            virtual_key: 75,
            label: "K",
        },
        BoardKey {
            virtual_key: 76,
            label: "L",
        },
        BoardKey {
            virtual_key: 186,
            label: ";",
        },
        BoardKey {
            virtual_key: 222,
            label: "'",
        },
    ],
    &[
        BoardKey {
            virtual_key: 90,
            label: "Z",
        },
        BoardKey {
            virtual_key: 88,
            label: "X",
        },
        BoardKey {
            virtual_key: 67,
            label: "C",
        },
        BoardKey {
            virtual_key: 86,
            label: "V",
        },
        BoardKey {
            virtual_key: 66,
            label: "B",
        },
        BoardKey {
            virtual_key: 78,
            label: "N",
        },
        BoardKey {
            virtual_key: 77,
            label: "M",
        },
        BoardKey {
            virtual_key: 188,
            label: ",",
        },
        BoardKey {
            virtual_key: 190,
            label: ".",
        },
        BoardKey {
            virtual_key: 191,
            label: "/",
        },
    ],
    &[
        BoardKey {
            virtual_key: 32,
            label: "Space",
        },
        BoardKey {
            virtual_key: 8,
            label: "Backspace",
        },
        BoardKey {
            virtual_key: 45,
            label: "Ins",
        },
        BoardKey {
            virtual_key: 46,
            label: "Del",
        },
        BoardKey {
            virtual_key: 36,
            label: "Home",
        },
        BoardKey {
            virtual_key: 35,
            label: "End",
        },
        BoardKey {
            virtual_key: 33,
            label: "PgUp",
        },
        BoardKey {
            virtual_key: 34,
            label: "PgDn",
        },
    ],
    &[
        BoardKey {
            virtual_key: 38,
            label: "↑",
        },
        BoardKey {
            virtual_key: 37,
            label: "←",
        },
        BoardKey {
            virtual_key: 40,
            label: "↓",
        },
        BoardKey {
            virtual_key: 39,
            label: "→",
        },
    ],
    &[
        BoardKey {
            virtual_key: 5,
            label: "Mouse4",
        },
        BoardKey {
            virtual_key: 6,
            label: "Mouse5",
        },
    ],
];

pub(super) static NUMPAD_ROWS: &[&[BoardKey]] = &[
    &[
        BoardKey {
            virtual_key: 103,
            label: "Num7",
        },
        BoardKey {
            virtual_key: 104,
            label: "Num8",
        },
        BoardKey {
            virtual_key: 105,
            label: "Num9",
        },
        BoardKey {
            virtual_key: 111,
            label: "Num/",
        },
    ],
    &[
        BoardKey {
            virtual_key: 100,
            label: "Num4",
        },
        BoardKey {
            virtual_key: 101,
            label: "Num5",
        },
        BoardKey {
            virtual_key: 102,
            label: "Num6",
        },
        BoardKey {
            virtual_key: 106,
            label: "Num*",
        },
    ],
    &[
        BoardKey {
            virtual_key: 97,
            label: "Num1",
        },
        BoardKey {
            virtual_key: 98,
            label: "Num2",
        },
        BoardKey {
            virtual_key: 99,
            label: "Num3",
        },
        BoardKey {
            virtual_key: 109,
            label: "Num-",
        },
    ],
    &[
        BoardKey {
            virtual_key: 96,
            label: "Num0",
        },
        BoardKey {
            virtual_key: 110,
            label: "Num.",
        },
        BoardKey {
            virtual_key: 107,
            label: "Num+",
        },
    ],
];
