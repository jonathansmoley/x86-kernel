// src/main.rs

#![no_std] // don't link Rust std lib
#![no_main] // disable all Rust entry points
#![feature(custom_test_frameworks)]
#![test_runner(x86_kernel::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use x86_kernel::println;

/**
 * entry point to program, default for most systems
 * 'extern "C"' tells compiler to use C-style fxn calling
 * '!' return type is: don't return
 * linker looks for a fxn name `_start` by default
 */
/**
 * unsafe:
 * - still allows safety checks
 * - tells compiler ops are valid
 * - actions possible:
 *  - dereference raw pointer
 *  - call unsafe fxn or mthd
 *  - access/modify static var
 *  - implement unsafe trait
 *  - access fields of `union`
 */
#[unsafe(no_mangle)] // don't mangle name of '_start' fxn
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    x86_kernel::init();

    #[cfg(test)]
    test_main();

    println!("It didn't crash!");
    x86_kernel::hlt_loop();
}

// called on panic
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    x86_kernel::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    x86_kernel::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1, 1);
}
