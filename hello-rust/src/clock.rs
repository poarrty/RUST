use stm32f4xx_hal::{pac, prelude::*};

pub fn init_clocks(rcc: pac::RCC) -> stm32f4xx_hal::rcc::Clocks{
    let rcc = rcc.constrain();
    let clocks = rcc.cfgr
        .use_hse(12.MHz())
        .sysclk(144.MHz())
        .pclk1(42.MHz())
        .pclk2(84.MHz())
        .freeze();
    clocks  // free() 返回原 pac::RCC
}

