use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::PIN_6;


pub fn init(pin: PIN_6) -> Input<'static> {
    Input::new(pin, Pull::Down)
}


pub fn is_sound_detected(sensor: &Input<'_>) -> bool {
    sensor.is_high()
}
