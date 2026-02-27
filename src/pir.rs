use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::PIN_5;


pub fn init(pin: PIN_5) -> Input<'static> {
    Input::new(pin, Pull::Down)
}

pub fn is_motion_detected(sensor: &Input<'_>) -> bool {
    sensor.is_high()
}
