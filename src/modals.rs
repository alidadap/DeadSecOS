pub mod acpi {

    use x86_64::instructions::port::Port;
    pub fn shutdown() {
        let mut pm1a = Port::<u16>::new(0x604);
    unsafe {
        pm1a.write(0x2000);
    }
    }
    pub fn reboot() {
        let mut reset_port = Port::<u8>::new(0xCF9);
    unsafe {
        reset_port.write(0x06); 
    }
    }
}

pub mod vga {
    use x86_64::instructions::port::Port;

    pub const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
    pub const MAX_Y: usize = 25;
    pub const MAX_X: usize = 80;

    pub static mut CURSOR_POS: [usize; 2] = [0, 0];
    // init screen
    pub fn init() {
        let u8bgcolor = 0x00 as u8;
        let u8fgcolor = 0x07 as u8;
        let color: u8 = u8bgcolor + u8fgcolor;
        let screen = MAX_Y * MAX_X;
        for i in 0..screen {
            unsafe {
                *VGA_BUFFER.offset(i as isize * 2) = ' ' as u8;

                *VGA_BUFFER.offset(i as isize * 2 + 1) = color;
            }
        }
        set_cursor_pos(0, 0);
    }

    // set cursor position
    pub fn set_cursor_pos(x: usize, y: usize) {
        unsafe {
            CURSOR_POS[0] = x;
            CURSOR_POS[1] = y;

            let pos = CURSOR_POS[1] * 80 + CURSOR_POS[0];
            let mut cmd = Port::<u8>::new(0x3d4);
            let mut data = Port::<u8>::new(0x3d5);
            cmd.write(0x0f);
            data.write((pos & 0xff) as u8);
            cmd.write(0x0e);
            data.write(((pos >> 8) & 0xff) as u8);
        }
    }

    // write string
    pub fn write_char(char: char, bgcolor: u8, fgcolor: u8) {
        let u8bgcolor = bgcolor;
        let u8fgcolor = fgcolor;
        let color: u8 = u8bgcolor + u8fgcolor;
        unsafe {
            let mut pos = CURSOR_POS[0];

            if CURSOR_POS[1] != 0 {
                pos = ((CURSOR_POS[1] + 1) * MAX_X - MAX_X) + CURSOR_POS[0];
            }
            *VGA_BUFFER.offset((pos) as isize * 2) = char as u8;
            *VGA_BUFFER.offset((pos) as isize * 2 + 1) = color;
            set_cursor_pos(CURSOR_POS[0] + 1, CURSOR_POS[1]);
        }
    }

    pub fn write_char_wscp(char: char, bgcolor: u8, fgcolor: u8) {
        let u8bgcolor = bgcolor;
        let u8fgcolor = fgcolor;
        let color: u8 = u8bgcolor + u8fgcolor;
        unsafe {
            let mut pos = CURSOR_POS[0];

            if CURSOR_POS[1] != 0 {
                pos = ((CURSOR_POS[1] + 1) * MAX_X - MAX_X) + CURSOR_POS[0];
            }
            *VGA_BUFFER.offset((pos) as isize * 2) = char as u8;
            *VGA_BUFFER.offset((pos) as isize * 2 + 1) = color;
        }
    }

    pub fn unwrite() {
        unsafe {
            let mut pos = CURSOR_POS[0];

            if CURSOR_POS[1] != 0 {
                pos = ((CURSOR_POS[1] + 1) * MAX_X - MAX_X) + CURSOR_POS[0];
            }

            *VGA_BUFFER.offset((pos) as isize * 2) = ' ' as u8;

            *VGA_BUFFER.offset((pos) as isize * 2 + 1) = 0x00;
        }
    }
}

pub mod keyboard {

    use x86_64::instructions::port::Port;

    use crate::modals::vga;

    pub enum ScanCode {
        // Horof e kecil
        A = 0x1E,
        B = 0x30,
        C = 0x2E,
        D = 0x20,
        E = 0x12,
        F = 0x21,
        G = 0x22,
        H = 0x23,
        I = 0x17,
        J = 0x24,
        K = 0x25,
        L = 0x26,
        M = 0x32,
        N = 0x31,
        O = 0x18,
        P = 0x19,
        Q = 0x10,
        R = 0x13,
        S = 0x1F,
        T = 0x14,
        U = 0x16,
        V = 0x2F,
        W = 0x11,
        X = 0x2D,
        Y = 0x15,
        Z = 0x2C,

        // Adad ha
        Num1 = 0x02,
        Num2 = 0x03,
        Num3 = 0x04,
        Num4 = 0x05,
        Num5 = 0x06,
        Num6 = 0x07,
        Num7 = 0x08,
        Num8 = 0x09,
        Num9 = 0x0A,
        Num0 = 0x0B,

        // Key haye control
        Enter = 0x1C,
        EnterNumpad = 0x60,
        Space = 0x39,
        Backspace = 0x0E,
        Tab = 0x0F,
        CapsLock = 0x3A,
        LeftShift = 0x2A,
        RightShift = 0x36,
        LeftCtrl = 0x1D,
        RightCtrl = 0xE0_1D,
        LeftAlt = 0x38,
        RightAlt = 0xE0_38,
        Escape = 0x01,

        // Function keys
        F1 = 0x3B,
        F2 = 0x3C,
        F3 = 0x3D,
        F4 = 0x3E,
        F5 = 0x3F,
        F6 = 0x40,
        F7 = 0x41,
        F8 = 0x42,
        F9 = 0x43,
        F10 = 0x44,
        F11 = 0x57,
        F12 = 0x58,

        // Arrow keys
        Up = 0xE0_48,
        Down = 0xE0_50,
        Left = 0xE0_4B,
        Right = 0xE0_4D,

        // Other
        Home = 0xE0_47,
        End = 0xE0_4F,
        PageUp = 0xE0_49,
        PageDown = 0xE0_51,
        Insert = 0xE0_52,
        Delete = 0xE0_53,
    }

    pub static MAX_BUFFER_SIZE: usize = 64;

    pub fn scan_code_to_char(code: u8) -> Option<char> {
        match code {
            0x1E => Some('a'),
            0x30 => Some('b'),
            0x2E => Some('c'),
            0x20 => Some('d'),
            0x12 => Some('e'),
            0x21 => Some('f'),
            0x22 => Some('g'),
            0x23 => Some('h'),
            0x17 => Some('i'),
            0x24 => Some('j'),
            0x25 => Some('k'),
            0x26 => Some('l'),
            0x32 => Some('m'),
            0x31 => Some('n'),
            0x18 => Some('o'),
            0x19 => Some('p'),
            0x10 => Some('q'),
            0x13 => Some('r'),
            0x1F => Some('s'),
            0x14 => Some('t'),
            0x16 => Some('u'),
            0x2F => Some('v'),
            0x11 => Some('w'),
            0x2D => Some('x'),
            0x15 => Some('y'),
            0x2C => Some('z'),
            0x02 => Some('1'),
            0x03 => Some('2'),
            0x04 => Some('3'),
            0x05 => Some('4'),
            0x06 => Some('5'),
            0x07 => Some('6'),
            0x08 => Some('7'),
            0x09 => Some('8'),
            0x0A => Some('9'),
            0x0B => Some('0'),
            0x39 => Some(' '),
            _ => None,
        }
    }

    pub fn read_key(c: &mut char, code: &mut u8, stream: bool) {
        let mut status = Port::<u8>::new(0x64);
        let mut key = Port::<u8>::new(0x60);

        unsafe {
            while (status.read() & 0x01) == 0 {}

            let key_code = key.read();
            *code = key_code;

            if (key_code & 0x80) == 0 {
                match scan_code_to_char(key_code) {
                    Some(ch) => {
                        *c = ch;
                        if stream && ch != '\0' && key_code != ScanCode::Enter as u8 {
                            vga::write_char(ch, 0x00, 0x07);
                        }
                    }
                    None => {
                        *c = '\0';
                    }
                }
            } else {
                *c = '\0';
            }
        }
    }

    pub fn read_line(buffer: &mut [u8; MAX_BUFFER_SIZE]) -> &str {
        let mut key_code = 0x00;
        let mut c = '\0';
        let mut position = 0;

        unsafe {
            while position < MAX_BUFFER_SIZE {
                read_key(&mut c, &mut key_code, true);

                match key_code as u32 {
                    x if x == ScanCode::Enter as u32 => {
                        break;
                    }

                    x if x == ScanCode::Backspace as u32 => {
                        if position > 0 {
                            position -= 1;

                            vga::set_cursor_pos(vga::CURSOR_POS[0] - 1, vga::CURSOR_POS[1]);
                            vga::unwrite();
                        }
                    }

                    _ => {
                        if c != '\0' {
                            buffer[position] = c as u8;
                            position += 1;
                        }
                    }
                }
            }

            core::str::from_utf8_unchecked(&buffer[0..position])
        }
    }
}

pub mod console {
    use crate::modals::vga::{self, set_cursor_pos};

    pub mod colors {

        #[repr(u8)]
        pub enum FG {
            BLACK = 0x00,
            BLUE = 0x01,
            GREEN = 0x02,
            CYAN = 0x03,
            RED = 0x04,
            PURPLE = 0x05,
            YELLOW = 0x06,
            MILK = 0x07,
            GRAY = 0x08,
            LIGHTBLUE = 0x09,
            LIGHTGREEN = 0x0a,
            AQUA = 0x0b,
            LIGHTRED = 0x0c,
            PINK = 0x0d,
            LIGHTYELLOW = 0x0e,
            WHITE = 0x0f,
        }

        #[repr(u8)]
        pub enum BG {
            BLACK = 0x00,
            BLUE = 0x10,
            GREEN = 0x20,
            CYAN = 0x30,
            RED = 0x40,
            PURPLE = 0x50,
            YELLOW = 0x60,
            MILK = 0x70,
            GRAY = 0x80,
            LIGHTBLUE = 0x90,
            LIGHTGREEN = 0xa0,
            AQUA = 0xb0,
            LIGHTRED = 0xc0,
            PINK = 0xd0,
            LIGHTYELLOW = 0xe0,
            WHITE = 0xf0,
        }
    }

    pub fn clear() {
        set_cursor_pos(0, 0);
        let screen = vga::MAX_Y * vga::MAX_X;
        for _i in 0..screen {
            vga::write_char(' ', colors::BG::BLACK as u8, colors::FG::MILK as u8);
        }
        set_cursor_pos(0, 0);
    }

    pub fn write(message: &str, bgcolor: colors::BG, fgcolor: colors::FG) {
        let bg = bgcolor as u8;
        let fg = fgcolor as u8;

        for char in message.as_bytes().iter() {
            let c = *char as char;
            vga::write_char(c, bg as u8, fg as u8);
        }
    }

    // write string and new line
    pub fn write_line(message: &str, bgcolor: colors::BG, fgcolor: colors::FG) {
        write(message, bgcolor, fgcolor);
        unsafe {
            vga::set_cursor_pos(0, vga::CURSOR_POS[1] + 1);
        }
    }

    pub fn log(from: &str, message: &str, color: colors::FG) {
        write("[ ", colors::BG::BLACK, colors::FG::WHITE);
        write(from, colors::BG::BLACK, color);
        write(" ] ", colors::BG::BLACK, colors::FG::WHITE);
        write_line(message, colors::BG::BLACK, colors::FG::MILK);
    }
}
