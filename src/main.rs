#![no_std]
#![no_main]

mod touch;
mod pir;
mod sound;

use defmt::*;
use embassy_executor::Spawner;
use embassy_rp::gpio::Level;
use embassy_rp::pio::{Pio, Config, ShiftConfig, ShiftDirection, Tx};
use embassy_rp::peripherals::{PIO0, PIN_4, PIN_5, PIN_6, PIN_8};
use embassy_time::{Duration, Timer};
use fixed::types::U16F16;
use smart_leds_trait::RGB8;
use {defmt_rtt as _, panic_probe as _};

static PIO_IRQ_HANDLER: embassy_rp::pio::InterruptHandler<PIO0> = embassy_rp::pio::InterruptHandler::new();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Sistem pornit");

    let p = embassy_rp::init(Default::default());

    let touch_sensor = touch::init(p.PIN_4);
    let pir_sensor = pir::init(p.PIN_5);
    let sound_sensor = sound::init(p.PIN_6);

    
    let Pio {
        mut common,
        sm0,
        ..
    } = Pio::new(p.PIO0, &PIO_IRQ_HANDLER);

    let program = pio_proc::pio_asm!(
        ".side_set 1",
        ".wrap_target",
        "bitloop:",
        "   out x, 1       side 0 [1]",
        "   jmp !x, do_zero side 1 [1]",
        "do_one:",
        "   jmp  bitloop    side 1 [3]",
        "do_zero:",
        "   nop             side 0 [3]",
        ".wrap"
    );

    let installed = common.install(&program.program).unwrap();

    let out_pin = common.make_pio_pin(p.PIN_8);

    let mut config = Config::default();
    config.use_program(&installed, &[&out_pin]);
    config.set_out_pins(&[&out_pin]);
    config.set_set_pins(&[&out_pin]);
    config.set_shift_out(ShiftConfig::LEFT, 32);
    config.clock_divider = U16F16::from_num(2.0);

    let mut sm = common.sm0.configure(config);
    sm.set_enable(true);
    let mut tx: Tx<'_, _, _> = sm.tx();

    loop {
        let color = if touch::is_touched(&touch_sensor) {
            info!("Atingere detectata");
            RGB8::new(255, 0, 0)
        } else if pir::is_motion_detected(&pir_sensor) {
            info!("Miscare detectata");
            RGB8::new(0, 255, 0)
        } else if sound::is_sound_detected(&sound_sensor) {
            info!("Sunet detectat");
            RGB8::new(0, 0, 255)
        } else {
            RGB8::new(0, 0, 0)
        };

        let grb = ((color.g as u32) << 16) | ((color.r as u32) << 8) | (color.b as u32);

        while tx.is_full() {}
        tx.push(grb);

        Timer::after(Duration::from_millis(100)).await;
    }
}
