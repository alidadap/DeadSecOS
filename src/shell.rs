pub mod func {

    use crate::modals::acpi;
    use crate::modals::console;
    use crate::modals::vga;
    use crate::modals::{
        keyboard,
        vga::{MAX_X, MAX_Y, set_cursor_pos, write_char, write_char_wscp},
    };
    pub fn prompt() {
        console::write("[ ", console::colors::BG::BLACK, console::colors::FG::WHITE);
        console::write(
            "shell",
            console::colors::BG::BLACK,
            console::colors::FG::BLUE,
        );
        console::write(" ]", console::colors::BG::BLACK, console::colors::FG::WHITE);
        console::write(
            " --$ ",
            console::colors::BG::BLACK,
            console::colors::FG::MILK,
        );
    }
    pub fn main() {
        let app = "shell";
        const COLOR: console::colors::FG = console::colors::FG::BLUE;
        console::log(app, "im loaded", COLOR);
        loop {
            prompt();
            let mut buffer: [u8; 64] = [0; 64];
            let str = keyboard::read_line(&mut buffer);
            console::write_line("", console::colors::BG::BLACK, console::colors::FG::MILK);

            if str == "game" {
                game();
            }
            if str == "clear" {
                console::clear();
            }
            if str == "reboot" {
                acpi::reboot();
            }
            if str == "shutdown" {
                acpi::shutdown();
            }
        }
    }
    pub fn game() {
        fn draw() {
            vga::init();

            for i in 0..MAX_X {
                set_cursor_pos(i, 0);
                write_char(' ', 0xf0, 0x0f);
            }
            for i in 0..MAX_X {
                set_cursor_pos(i, MAX_Y - 1);
                write_char(' ', 0xf0, 0x0f);
            }

            for i in 0..MAX_Y {
                set_cursor_pos(MAX_X - 1, i);
                write_char(' ', 0xf0, 0x0f);
            }
            for i in 0..MAX_Y {
                set_cursor_pos(0, i);
                write_char(' ', 0xf0, 0x0f);
            }
        }
        draw();
        let mut player_pos: [usize; 2] = [40, 13];
        set_cursor_pos(player_pos[0], player_pos[1]);
        loop {
            let mut char = ' ';
            let mut code = 0x00;
            keyboard::read_key(&mut char, &mut code, true);

            if code == keyboard::ScanCode::Escape as u8 {
                break;
            }

            if code == keyboard::ScanCode::Right as u8 && player_pos[0] < MAX_X - 2 {
                player_pos[0] += 1;
            }
            if code == keyboard::ScanCode::Left as u8 && player_pos[0] > 1 {
                player_pos[0] -= 1;
            }
            if code == keyboard::ScanCode::Down as u8 && player_pos[1] < MAX_Y - 2 {
                player_pos[1] += 1;
            }
            if code == keyboard::ScanCode::Up as u8 && player_pos[1] > 1 {
                player_pos[1] -= 1;
            }
            draw();
            set_cursor_pos(player_pos[0], player_pos[1]);
            write_char_wscp('p', 0x00, 0x0f);
        }
    }
}
