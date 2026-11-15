#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use panic_halt as _;

#[cfg(feature = "nrf52840")]
use nrf52840_pac as pac;
#[cfg(feature = "stm32f103")]
use stm32f1::stm32f103 as pac;
#[cfg(feature = "stm32f401")]
use stm32f4::stm32f401 as pac;
#[cfg(feature = "stm32f411")]
use stm32f4::stm32f411 as pac;

// Keep the reset system clocks: HSI on STM32, fixed 64 MHz on nRF52840.
// Unlike test2, this example does not configure a PLL or require a crystal.
#[cfg(feature = "stm32f103")]
const CORE_HZ: u32 = 8_000_000;
#[cfg(any(feature = "stm32f401", feature = "stm32f411"))]
const CORE_HZ: u32 = 16_000_000;
#[cfg(feature = "nrf52840")]
const CORE_HZ: u32 = 64_000_000;

#[cfg(feature = "stm32f103")]
fn init() -> pac::Peripherals {
    let p = pac::Peripherals::take().unwrap();

    p.RCC.apb2enr().modify(|_, w| {
        w.iopaen().enabled();
        w.iopcen().enabled()
    });
    // Read back the enable register before accessing the GPIO peripherals.
    let _ = p.RCC.apb2enr().read();

    // PC13 LED is active low: set the output latch high before enabling it.
    p.GPIOC.bsrr().write(|w| w.bs13().set_bit());
    p.GPIOC.crh().modify(|_, w| {
        w.mode13().output();
        w.cnf13().push_pull()
    });

    // MCO = SYSCLK (8 MHz) on PA8, alternate push-pull at 50 MHz pin speed.
    p.GPIOA.crh().modify(|_, w| {
        w.mode8().output50();
        w.cnf8().alt_push_pull()
    });
    p.RCC.cfgr().modify(|_, w| w.mco().sysclk());
    p
}

#[cfg(any(feature = "stm32f401", feature = "stm32f411"))]
fn init() -> pac::Peripherals {
    let p = pac::Peripherals::take().unwrap();
    let pa = &p.GPIOA;
    let pc = &p.GPIOC;

    p.RCC.ahb1enr().modify(|_, w| {
        w.gpioaen().enabled();
        w.gpiocen().enabled()
    });
    let _ = p.RCC.ahb1enr().read();

    // MCO1 on PA8, MCO2 on PC9; AF0 is the reset alternate-function value.
    pa.otyper().modify(|_, w| w.ot8().push_pull());
    pa.ospeedr().modify(|_, w| w.ospeedr8().very_high_speed());
    pa.moder().modify(|_, w| w.moder8().alternate());
    pc.otyper().modify(|_, w| w.ot9().push_pull());
    pc.ospeedr().modify(|_, w| w.ospeedr9().very_high_speed());
    pc.moder().modify(|_, w| w.moder9().alternate());
    p.RCC.cfgr().modify(|_, w| {
        w.mco1pre().div5();
        w.mco1().hsi();
        w.mco2pre().div5();
        w.mco2().sysclk()
    });

    #[cfg(any(feature = "nucleo_f401", feature = "nucleo_f411"))]
    {
        // Nucleo LD2 is active high on PA5.
        pa.bsrr().write(|w| w.br5().set_bit());
        pa.otyper().modify(|_, w| w.ot5().push_pull());
        pa.ospeedr().modify(|_, w| w.ospeedr5().low_speed());
        pa.moder().modify(|_, w| w.moder5().output());
    }
    #[cfg(any(feature = "black_pill", feature = "black_pill_f401"))]
    {
        // Black Pill LED is active low on PC13.
        pc.bsrr().write(|w| w.bs13().set_bit());
        pc.otyper().modify(|_, w| w.ot13().push_pull());
        pc.ospeedr().modify(|_, w| w.ospeedr13().low_speed());
        pc.moder().modify(|_, w| w.moder13().output());
    }
    p
}

#[cfg(feature = "nrf52840_dk")]
const LED_PINS: [usize; 4] = [13, 14, 15, 16];
#[cfg(any(feature = "nrf52840_dongle", feature = "nrf52840_dongle_sd"))]
const LED_PINS: [usize; 4] = [6, 8, 9, 12];

#[cfg(feature = "nrf52840")]
fn init() -> pac::Peripherals {
    let p = pac::Peripherals::take().unwrap();
    for (index, pin) in LED_PINS.into_iter().enumerate() {
        // Dongle RGB green is P1.09; all other LEDs are on port 0.
        #[cfg(any(feature = "nrf52840_dongle", feature = "nrf52840_dongle_sd"))]
        let port: &pac::p0::RegisterBlock = if index == 2 { &p.P1 } else { &p.P0 };
        #[cfg(feature = "nrf52840_dk")]
        let port = {
            let _ = index;
            &p.P0
        };
        // All Nordic LEDs are active low; start with their output latch high.
        // SAFETY: pin is a valid GPIO index from the board's LED_PINS table.
        port.outset.write(|w| unsafe { w.bits(1 << pin) });
        port.pin_cnf[pin].write(|w| {
            w.dir().output();
            w.input().disconnect();
            w.pull().disabled();
            w.drive().s0s1();
            w.sense().disabled()
        });
    }
    p
}

#[cfg(feature = "stm32f103")]
fn set_led(p: &pac::Peripherals, state: bool) {
    p.GPIOC.bsrr().write(|w| {
        if state {
            w.br13().set_bit()
        } else {
            w.bs13().set_bit()
        }
    });
}

#[cfg(any(feature = "stm32f401", feature = "stm32f411"))]
fn set_led(p: &pac::Peripherals, state: bool) {
    #[cfg(any(feature = "nucleo_f401", feature = "nucleo_f411"))]
    p.GPIOA.bsrr().write(|w| {
        if state {
            w.bs5().set_bit()
        } else {
            w.br5().set_bit()
        }
    });
    #[cfg(any(feature = "black_pill", feature = "black_pill_f401"))]
    p.GPIOC.bsrr().write(|w| {
        if state {
            w.br13().set_bit()
        } else {
            w.bs13().set_bit()
        }
    });
}

#[cfg(feature = "nrf52840")]
fn set_led(p: &pac::Peripherals, state: bool) {
    // SAFETY: LED_PINS[0] is a valid port 0 GPIO index.
    if state {
        p.P0.outclr.write(|w| unsafe { w.bits(1 << LED_PINS[0]) });
    } else {
        p.P0.outset.write(|w| unsafe { w.bits(1 << LED_PINS[0]) });
    }
}

#[cfg(feature = "nrf52840")]
fn set_secondary_leds(p: &pac::Peripherals, selected: usize, state: bool) {
    for (index, pin) in LED_PINS.into_iter().enumerate().skip(1) {
        #[cfg(any(feature = "nrf52840_dongle", feature = "nrf52840_dongle_sd"))]
        let port: &pac::p0::RegisterBlock = if index == 2 { &p.P1 } else { &p.P0 };
        #[cfg(feature = "nrf52840_dk")]
        let port = &p.P0;
        // SAFETY: pin is a valid GPIO index from the board's LED_PINS table.
        if state && index - 1 == selected {
            port.outclr.write(|w| unsafe { w.bits(1 << pin) });
        } else {
            port.outset.write(|w| unsafe { w.bits(1 << pin) });
        }
    }
}

#[entry]
fn main() -> ! {
    let p = init();
    let cp = cortex_m::Peripherals::take().unwrap();
    let mut delay = Delay::new(cp.SYST, CORE_HZ);

    loop {
        // Match test2: three 100 ms pulses, 400 ms off, then a 1 s pause.
        for _index in 0..3 {
            #[cfg(feature = "nrf52840")]
            set_secondary_leds(&p, _index, false);
            set_led(&p, true);
            delay.delay_ms(100);

            set_led(&p, false);
            #[cfg(feature = "nrf52840")]
            set_secondary_leds(&p, _index, true);
            delay.delay_ms(400);
        }
        delay.delay_ms(1000);
    }
}
