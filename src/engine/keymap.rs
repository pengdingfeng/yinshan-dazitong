#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finger {
    LeftPinky,
    LeftRing,
    LeftMiddle,
    LeftIndex,
    RightIndex,
    RightMiddle,
    RightRing,
    RightPinky,
    Thumb,
}

impl Finger {
    pub const LEGEND: [Finger; 8] = [
        Finger::LeftPinky,
        Finger::LeftRing,
        Finger::LeftMiddle,
        Finger::LeftIndex,
        Finger::RightIndex,
        Finger::RightMiddle,
        Finger::RightRing,
        Finger::RightPinky,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Finger::LeftPinky => "左手小指",
            Finger::LeftRing => "左手无名指",
            Finger::LeftMiddle => "左手中指",
            Finger::LeftIndex => "左手食指",
            Finger::RightIndex => "右手食指",
            Finger::RightMiddle => "右手中指",
            Finger::RightRing => "右手无名指",
            Finger::RightPinky => "右手小指",
            Finger::Thumb => "拇指",
        }
    }

    pub fn is_left(self) -> bool {
        matches!(self, Finger::LeftPinky | Finger::LeftRing | Finger::LeftMiddle | Finger::LeftIndex)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum PhysKey {
    Backquote,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Digit0,
    Minus,
    Equal,
    Tab,
    Q,
    W,
    E,
    R,
    T,
    Y,
    U,
    I,
    O,
    P,
    BracketLeft,
    BracketRight,
    Backslash,
    CapsLock,
    A,
    S,
    D,
    F,
    G,
    H,
    J,
    K,
    L,
    Semicolon,
    Quote,
    Enter,
    ShiftLeft,
    Z,
    X,
    C,
    V,
    B,
    N,
    M,
    Comma,
    Period,
    Slash,
    ShiftRight,
    Space,
    Backspace,
    Escape,
}

pub struct KeyDef {
    pub key: PhysKey,
    pub label: &'static str,
    pub shifted_label: Option<&'static str>,
    pub width_units: f32,
    pub finger: Option<Finger>,
}

impl KeyDef {
    fn new(key: PhysKey, label: &'static str, finger: Finger) -> Self {
        Self { key, label, shifted_label: None, width_units: 1.0, finger: Some(finger) }
    }

    fn wide(key: PhysKey, label: &'static str, units: f32, finger: Finger) -> Self {
        Self { key, label, shifted_label: None, width_units: units, finger: Some(finger) }
    }

    fn shifted(mut self, shifted: &'static str) -> Self {
        self.shifted_label = Some(shifted);
        self
    }
}

use Finger::*;

pub fn key_rows() -> Vec<Vec<KeyDef>> {
    vec![
        vec![
            KeyDef::new(PhysKey::Backquote, "`", LeftPinky).shifted("~"),
            KeyDef::new(PhysKey::Digit1, "1", LeftPinky).shifted("!"),
            KeyDef::new(PhysKey::Digit2, "2", LeftRing).shifted("@"),
            KeyDef::new(PhysKey::Digit3, "3", LeftMiddle).shifted("#"),
            KeyDef::new(PhysKey::Digit4, "4", LeftIndex).shifted("$"),
            KeyDef::new(PhysKey::Digit5, "5", LeftIndex).shifted("%"),
            KeyDef::new(PhysKey::Digit6, "6", RightIndex).shifted("^"),
            KeyDef::new(PhysKey::Digit7, "7", RightIndex).shifted("&"),
            KeyDef::new(PhysKey::Digit8, "8", RightMiddle).shifted("*"),
            KeyDef::new(PhysKey::Digit9, "9", RightRing).shifted("("),
            KeyDef::new(PhysKey::Digit0, "0", RightPinky).shifted(")"),
            KeyDef::new(PhysKey::Minus, "-", RightPinky).shifted("_"),
            KeyDef::new(PhysKey::Equal, "=", RightPinky).shifted("+"),
            KeyDef::wide(PhysKey::Backspace, "Backspace", 2.0, RightPinky),
        ],
        vec![
            KeyDef::wide(PhysKey::Tab, "Tab", 1.5, LeftPinky),
            KeyDef::new(PhysKey::Q, "Q", LeftPinky),
            KeyDef::new(PhysKey::W, "W", LeftRing),
            KeyDef::new(PhysKey::E, "E", LeftMiddle),
            KeyDef::new(PhysKey::R, "R", LeftIndex),
            KeyDef::new(PhysKey::T, "T", LeftIndex),
            KeyDef::new(PhysKey::Y, "Y", RightIndex),
            KeyDef::new(PhysKey::U, "U", RightIndex),
            KeyDef::new(PhysKey::I, "I", RightMiddle),
            KeyDef::new(PhysKey::O, "O", RightRing),
            KeyDef::new(PhysKey::P, "P", RightPinky),
            KeyDef::new(PhysKey::BracketLeft, "[", RightPinky).shifted("{"),
            KeyDef::new(PhysKey::BracketRight, "]", RightPinky).shifted("}"),
            KeyDef::wide(PhysKey::Backslash, "\\", 1.5, RightPinky).shifted("|"),
        ],
        vec![
            KeyDef::wide(PhysKey::CapsLock, "Caps", 1.75, LeftPinky),
            KeyDef::new(PhysKey::A, "A", LeftPinky),
            KeyDef::new(PhysKey::S, "S", LeftRing),
            KeyDef::new(PhysKey::D, "D", LeftMiddle),
            KeyDef::new(PhysKey::F, "F", LeftIndex),
            KeyDef::new(PhysKey::G, "G", LeftIndex),
            KeyDef::new(PhysKey::H, "H", RightIndex),
            KeyDef::new(PhysKey::J, "J", RightIndex),
            KeyDef::new(PhysKey::K, "K", RightMiddle),
            KeyDef::new(PhysKey::L, "L", RightRing),
            KeyDef::new(PhysKey::Semicolon, ";", RightPinky).shifted(":"),
            KeyDef::new(PhysKey::Quote, "'", RightPinky).shifted("\""),
            KeyDef::wide(PhysKey::Enter, "Enter", 2.25, RightPinky),
        ],
        vec![
            KeyDef::wide(PhysKey::ShiftLeft, "Shift", 2.25, LeftPinky),
            KeyDef::new(PhysKey::Z, "Z", LeftPinky),
            KeyDef::new(PhysKey::X, "X", LeftRing),
            KeyDef::new(PhysKey::C, "C", LeftMiddle),
            KeyDef::new(PhysKey::V, "V", LeftIndex),
            KeyDef::new(PhysKey::B, "B", LeftIndex),
            KeyDef::new(PhysKey::N, "N", RightIndex),
            KeyDef::new(PhysKey::M, "M", RightIndex),
            KeyDef::new(PhysKey::Comma, ",", RightMiddle).shifted("<"),
            KeyDef::new(PhysKey::Period, ".", RightRing).shifted(">"),
            KeyDef::new(PhysKey::Slash, "/", RightPinky).shifted("?"),
            KeyDef::wide(PhysKey::ShiftRight, "Shift", 2.75, RightPinky),
        ],
        vec![KeyDef::wide(PhysKey::Space, "空格", 6.25, Thumb)],
    ]
}

impl PhysKey {
    pub fn ch(self, shift: bool) -> Option<char> {
        let (base, shifted) = match self {
            PhysKey::Backquote => ('`', '~'),
            PhysKey::Digit1 => ('1', '!'),
            PhysKey::Digit2 => ('2', '@'),
            PhysKey::Digit3 => ('3', '#'),
            PhysKey::Digit4 => ('4', '$'),
            PhysKey::Digit5 => ('5', '%'),
            PhysKey::Digit6 => ('6', '^'),
            PhysKey::Digit7 => ('7', '&'),
            PhysKey::Digit8 => ('8', '*'),
            PhysKey::Digit9 => ('9', '('),
            PhysKey::Digit0 => ('0', ')'),
            PhysKey::Minus => ('-', '_'),
            PhysKey::Equal => ('=', '+'),
            PhysKey::Q => ('q', 'Q'),
            PhysKey::W => ('w', 'W'),
            PhysKey::E => ('e', 'E'),
            PhysKey::R => ('r', 'R'),
            PhysKey::T => ('t', 'T'),
            PhysKey::Y => ('y', 'Y'),
            PhysKey::U => ('u', 'U'),
            PhysKey::I => ('i', 'I'),
            PhysKey::O => ('o', 'O'),
            PhysKey::P => ('p', 'P'),
            PhysKey::BracketLeft => ('[', '{'),
            PhysKey::BracketRight => (']', '}'),
            PhysKey::Backslash => ('\\', '|'),
            PhysKey::A => ('a', 'A'),
            PhysKey::S => ('s', 'S'),
            PhysKey::D => ('d', 'D'),
            PhysKey::F => ('f', 'F'),
            PhysKey::G => ('g', 'G'),
            PhysKey::H => ('h', 'H'),
            PhysKey::J => ('j', 'J'),
            PhysKey::K => ('k', 'K'),
            PhysKey::L => ('l', 'L'),
            PhysKey::Semicolon => (';', ':'),
            PhysKey::Quote => ('\'', '"'),
            PhysKey::Z => ('z', 'Z'),
            PhysKey::X => ('x', 'X'),
            PhysKey::C => ('c', 'C'),
            PhysKey::V => ('v', 'V'),
            PhysKey::B => ('b', 'B'),
            PhysKey::N => ('n', 'N'),
            PhysKey::M => ('m', 'M'),
            PhysKey::Comma => (',', '<'),
            PhysKey::Period => ('.', '>'),
            PhysKey::Slash => ('/', '?'),
            PhysKey::Space => (' ', ' '),
            _ => return None,
        };
        Some(if shift { shifted } else { base })
    }
}

pub fn key_for_char(ch: char) -> Option<(PhysKey, bool)> {
    const PRINTABLE: &[PhysKey] = &[
        PhysKey::Backquote, PhysKey::Digit1, PhysKey::Digit2, PhysKey::Digit3, PhysKey::Digit4,
        PhysKey::Digit5, PhysKey::Digit6, PhysKey::Digit7, PhysKey::Digit8, PhysKey::Digit9,
        PhysKey::Digit0, PhysKey::Minus, PhysKey::Equal, PhysKey::Q, PhysKey::W, PhysKey::E,
        PhysKey::R, PhysKey::T, PhysKey::Y, PhysKey::U, PhysKey::I, PhysKey::O, PhysKey::P,
        PhysKey::BracketLeft, PhysKey::BracketRight, PhysKey::Backslash, PhysKey::A, PhysKey::S,
        PhysKey::D, PhysKey::F, PhysKey::G, PhysKey::H, PhysKey::J, PhysKey::K, PhysKey::L,
        PhysKey::Semicolon, PhysKey::Quote, PhysKey::Z, PhysKey::X, PhysKey::C, PhysKey::V,
        PhysKey::B, PhysKey::N, PhysKey::M, PhysKey::Comma, PhysKey::Period, PhysKey::Slash,
        PhysKey::Space,
    ];
    for &k in PRINTABLE {
        if k.ch(false) == Some(ch) {
            return Some((k, false));
        }
        if k.ch(true) == Some(ch) {
            return Some((k, true));
        }
    }
    None
}

pub fn finger_of(key: PhysKey) -> Option<Finger> {
    for row in key_rows() {
        for def in row {
            if def.key == key {
                return def.finger;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_symbols_map_correctly() {
        assert_eq!(key_for_char('a'), Some((PhysKey::A, false)));
        assert_eq!(key_for_char('A'), Some((PhysKey::A, true)));
        assert_eq!(key_for_char(';'), Some((PhysKey::Semicolon, false)));
        assert_eq!(key_for_char('?'), Some((PhysKey::Slash, true)));
        assert_eq!(key_for_char(' '), Some((PhysKey::Space, false)));
        assert_eq!(key_for_char('中'), None);
    }

    #[test]
    fn fingers_follow_touch_typing_layout() {
        assert_eq!(finger_of(PhysKey::F), Some(Finger::LeftIndex));
        assert_eq!(finger_of(PhysKey::J), Some(Finger::RightIndex));
        assert_eq!(finger_of(PhysKey::A), Some(Finger::LeftPinky));
        assert_eq!(finger_of(PhysKey::Semicolon), Some(Finger::RightPinky));
        assert_eq!(finger_of(PhysKey::Space), Some(Finger::Thumb));
    }
}
