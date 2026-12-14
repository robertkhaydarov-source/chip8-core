// Отключаем стандартную библиотеку и стандартную точку входа main,
// так как мы работаем на голом железе без ОС.
#![no_std]
#![no_main]
use core::panic::PanicInfo;
use chip8_core::cpu::Cpu;
static GAMES: [&[u8]; 4] = [include_bytes!("../../roms/Tetris.ch8"), include_bytes!("../../roms/Pong.ch8"), include_bytes!("../../roms/Invaders.ch8"), include_bytes!("../../roms/Brix.ch8")];
// Обработчик паники: на голом железе при критической ошибке просто вешаем ядро.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> !{
    let vga = 0xb8000 as *mut u8;
    let mut cpu = Cpu::new();
    cpu.load_rom(GAMES[0]);
    unsafe {
        clear_screen(vga);
    }
    loop {
       unsafe {poll_keyboard(&mut cpu);}
        for _ in 0..10 {cpu.tick();}
        cpu.tick_timer();
        unsafe{
            render_display(vga, &cpu.display);
        }
        for _ in 0..50000 {core::hint::spin_loop();}
    }
}
// Заполняет весь текстовый буфер VGA (80 столбцов × 25 строк = 2000 ячеек)
// пробелами, чтобы стереть сообщения SeaBIOS и GRUB.
unsafe fn clear_screen(vga: *mut u8){
    for i in 0..4000{
        if i%2==0{
            core::ptr::write_volatile(vga.add(i), b' ');
        }
        else {
            core::ptr::write_volatile(vga.add(i), 0x0f);
        }
    }
}
// Упаковывает экран CHIP-8 (64×32) в матрицу 64×16 символов псевдографики CP437
// и выводит её по центру VGA-экрана (80×25).
unsafe fn render_display(vga: *mut u8, display: &[bool; 64*32]){
    let offset_x =8;
    let offset_y =4;
    for row in 0..16{
       let y_top=row*2;
        let y_bot = row*2+1;
        for x in 0..64{
            let top = display[y_top*64 + x];
            let bot = display[y_bot*64 + x];
            let ch: u8 = match (top, bot){
                (false, false) => 0x20,
                (true, false) => 0xDF,
                (false, true) => 0xDC,
                (true, true) => 0xDB
            };
            let idx = (offset_y +row)*80 + (offset_x + x);
            core::ptr::write_volatile(vga.add(idx*2), ch);
            core::ptr::write_volatile(vga.add(idx*2+1), 0x0a);
        }
    }
}
/// Читает один байт из указанного порта ввода-вывода x86.
///
/// # Safety
///
/// Вызывающий код должен гарантировать, что `port` является валидным портом I/O
/// и чтение из него не приведёт к нежелательным побочным эффектам оборудования.
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        core::arch::asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}
/// Переводит базовый скан-код PS/2 (Set 1) в индекс клавиши CHIP-8 (`0x0..=0xF`).
/// Возвращает `None`, если нажатая клавиша не используется в эмуляторе.
fn scancode(code: u8) -> Option<usize>{
    match code{
        0x02 => Some(0x1), // 1
        0x03 => Some(0x2), // 2
        0x04 => Some(0x3), // 3
        0x05 => Some(0xC), // 4

        0x10 => Some(0x4), //Q
        0x11 => Some(0x5), //W
        0x12 => Some(0x6), //E
        0x13 => Some(0xD), //R

        0x1E => Some(0x7), //A
        0x1F => Some(0x8), //S
        0x20 => Some(0x9), //D
        0x21 => Some(0xE), //F

        0x2C => Some(0xA), //Z
        0x2D => Some(0x0), //X
        0x2E => Some(0xB), //C
        0x2F => Some(0xF), //V
        _ => None,
    }
}
unsafe fn poll_keyboard(cpu: &mut Cpu){
    while unsafe {inb(0x64)}&1 != 0{
        let raw = unsafe{ inb(0x60)};
        let pressed = ( raw & 0x80) == 0;
        let key_code = raw & 0x7F;
        if pressed {
            if key_code >= 0x3B && key_code <= 0x3E{
                let game_idx = (key_code - 0x3B) as usize;

                *cpu = Cpu::new();

                cpu.load_rom(GAMES[game_idx]);
                continue;
            }
        }
        if let Some(index) = scancode(key_code){
            cpu.keypad[index] = pressed;
        }

    }
}



