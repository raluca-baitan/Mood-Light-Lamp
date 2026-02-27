use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::PIN_4;


pub fn init(pin: PIN_4) -> Input<'static> {
    Input::new(pin, Pull::Down)
}


pub fn is_touched(sensor: &Input<'_>) -> bool {
    sensor.is_high()
}
