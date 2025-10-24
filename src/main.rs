// disable standard libery
#![no_std]
#![no_main] // set for disable main fn
pub mod modals;
pub mod shell;
use core::panic::PanicInfo;
use shell::func;

use crate::modals::console;

// main func

#[unsafe(no_mangle)] // dont change fn name
pub extern "C" fn _start() {
    let app = "kernel";
    const COLOR: console::colors::FG = console::colors::FG::GREEN;
    console::log(app, "loading kernel shell ...", COLOR);

    func::main();

    console::log(app, "end of kernel ...", COLOR);
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
