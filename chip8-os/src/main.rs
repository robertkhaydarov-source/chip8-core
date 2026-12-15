// Отключаем стандартную библиотеку и стандартную точку входа main,
// так как мы работаем на голом железе без ОС.
#![no_std]
#![no_main]
use core::panic::PanicInfo;
use chip8_core::cpu::Cpu;
static GAMES: [&[u8]; 4] = [include_bytes!("../../roms/Tetris.ch8"), include_bytes!("../../roms/Pong.ch8"), include_bytes!("../../roms/Invaders.ch8"), include_bytes!("../../roms/Brix.ch8")];
static CONTROLS: [&[u8]; 4] = [
    b"TETRIS: [Q] Rotate  [W] Left  [E] Right  [A] Drop   ",
    b"PONG: P1 [1/Q] Up/Down  |  P2 [4/R] Up/Down         ",
    b"INVADERS: [Q] Left  [E] Right  [W] Start / Shoot    ",
    b"BRIX: [Q] Left  [E] Right                           ",
];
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
        draw_border(vga);
        draw_text(vga, 29, 1, b"CHIP-8 BARE-METAL OS", 0x0F);
        draw_text(vga, 16, 22, b"[5] TETRIS   [6] PONG   [7] INVADERS   [8] BRIX", 0x0E);
        draw_text(vga, 14, 23, CONTROLS[0], 0x07);
        init_speaker();
    }
    loop {
       unsafe {poll_keyboard(&mut cpu, vga);}
        for _ in 0..10 {cpu.tick();}
        cpu.tick_timer();
        unsafe { set_speaker(cpu.sound_timer > 0); }
        unsafe{
            render_display(vga, &cpu.display);
        }
        for _ in 0..50000 {core::hint::spin_loop();}
    }
}
/// Заполняет весь текстовый буфер VGA (`80 × 25` ячеек) пробелами,
/// очищая экран от сообщений BIOS и загрузчика GRUB.
///
/// # Safety
///
/// Указатель `vga` должен указывать на валидный буфер текстовой видеопамяти VGA (`0xb8000`)
/// размером не менее 4000 байт.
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
unsafe fn draw_text(vga: *mut u8, x: usize, y: usize, text: &[u8], color: u8) {
    for (i, &byte) in text.iter().enumerate() {
        let idx = y*80 + (x+i);
        vga.add(idx*2).write_volatile(byte);
        vga.add(idx*2+1).write_volatile(color);
    }
}
unsafe fn draw_border(vga: *mut u8) {
    for x in 8..72{
        draw_text(vga, x, 3, &[0xCD], 0x0B);
        draw_text(vga, x, 20, &[0xCD], 0x0B);

    }
    for y in 4..20{
        draw_text(vga, 7, y, &[0xBA], 0x0B);
        draw_text(vga, 72, y, &[0xBA], 0x0B);
    }

    draw_text(vga, 7, 3, &[0xC9], 0x0B);
    draw_text(vga, 72, 3, &[0xBB], 0x0B);
    draw_text(vga, 7, 20, &[0xC8], 0x0B);
    draw_text(vga, 72, 20, &[0xBC], 0x0B);

}


/// Отрисовывает буфер экрана CHIP-8 (`64 × 32`) в текстовый режим VGA (`80 × 25`)
/// по центру экрана, упаковывая по 2 вертикальных пикселя в один символ CP437.
///
/// # Safety
///
/// Указатель `vga` должен указывать на валидный буфер текстовой видеопамяти VGA (`0xb8000`).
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
/// Вычитывает все доступные скан-коды из контроллера PS/2,
/// обновляет состояние клавиш CHIP-8 и обрабатывает переключение ROM-ов (`5–8`).
///
/// # Safety
///
/// Выполняет прямое чтение из аппаратных портов ввода-вывода `0x64` и `0x60`.
unsafe fn poll_keyboard(cpu: &mut Cpu, vga: *mut u8) {
    while unsafe {inb(0x64)}&1 != 0{
        let raw = unsafe{ inb(0x60)};
        let pressed = ( raw & 0x80) == 0;
        let key_code = raw & 0x7F;
        if pressed {
            if key_code >= 0x06 && key_code <= 0x09{
                let game_idx = (key_code - 0x06) as usize;

                cpu.reset();

                cpu.load_rom(GAMES[game_idx]);
                draw_text(vga, 14, 23, CONTROLS[game_idx], 0x07);
                continue;
            }
        }
        if let Some(index) = scancode(key_code){
            cpu.keypad[index] = pressed;
        }

    }
}
/// Записывает один байт в указанный порт ввода-вывода x86.
///
/// # Safety
///
/// Вызывающий код должен гарантировать, что `port` является валидным портом I/O.
unsafe fn outb(port: u16, value: u8) {
    unsafe {
        core::arch::asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        options(nomem, nostack, preserves_flags)
        );
    }
}

/// Настраивает канал 2 таймера PIT (8253/8254) на генерацию сигнала ~440 Гц для PC Speaker.
///
/// # Safety
///
/// Выполняет прямую запись в аппаратные порты таймера PIT (`0x43`, `0x42`).
unsafe fn init_speaker() {
    let divisor: u16 = (1_193_180u32 / 440) as u16;
    unsafe {
        outb(0x43, 0xB6);
        outb(0x42, (divisor & 0xFF) as u8);
        outb(0x42, (divisor >> 8) as u8);
    }
}

/// Включает или выключает звук PC Speaker через порт контроллера `0x61`.
///
/// # Safety
///
/// Выполняет чтение и запись в аппаратный порт `0x61`.
unsafe fn set_speaker(on: bool) {
    unsafe {
        let tmp = inb(0x61);
        if on {
            outb(0x61, tmp | 0x03);
        } else {
            outb(0x61, tmp & 0xFC);
        }
    }
}



