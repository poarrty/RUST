//#![deny(unsafe_code)]
//#![deny(warnings)]
#![no_main]
#![no_std]

use panic_halt as _;

use stm32f4xx_hal::{
    pac,
    prelude::*,
    // serial::{Config, Serial},
    // interrupt
};
// use stm32f4xx_hal::serial::{Tx, Rx};
// use stm32f4xx_hal::pac::USART1;

use cortex_m_rt::entry;
use cortex_m::asm::delay;
// use cortex_m::interrupt::Mutex;

// use core::fmt::Write;
// use core::cell::RefCell;
//use nb::block;

mod usart;
mod clock;

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();

    let clocks= clock::init_clocks(p.RCC);

    let gpiob = p.GPIOB.split();
    let mut led = gpiob.pb4.into_push_pull_output();
    let mut i = 0;

    //debug init
    let gpioa = p.GPIOA.split();

    // 初始化 USART1
    usart::init(
        p.USART1,
        gpioa.pa9.into_alternate(),
        gpioa.pa10.into_alternate(),
        115_200,
        &clocks,
    );

    // 发送字符串示例
    usart::write_str("Hello world!\n");

    loop {
        reback_display();
        // 延迟，给硬件缓冲区时间
        delay(8_400_000); // 大约 50ms (取决于系统时钟)

        //led.set_high();
        for _ in 0..1_000_0 {
            led.set_low();
            i = i + 1;
        }


        for _ in 0..1_000_0 {
            led.set_high();
        }
    }
}


fn reback_display() -> (){
    // 获取一份缓冲区内容的快照
    let data = usart::peek_buffer();

    // 当数据长度达到阈值再处理
    if data.len() >= 10 {
        // 模拟“处理”：转换为大写
        // for &b in data.iter() {
        //     usart::write_byte(b);
        // }

        // 一次性发送整个缓冲区内容
        usart::write_buf(data.as_slice());

        // 或者如果你只想发送前 N 个字节
        //usart::write_buf_len(data.as_slice(), 10);

        // 清空缓冲区
        usart::clear_buffer();
    }
}