//包
use stm32f4xx_hal::{
    pac::USART1,
    serial::{Tx, Rx, Serial, Config},
    prelude::*,
    interrupt,
    gpio::gpioa::{PA9, PA10},
    gpio::Alternate,
};

use cortex_m::interrupt::Mutex;
use heapless::Vec;
use core::cell::RefCell;
use core::fmt::Write;




/// 宏：在临界区安全访问全局可变资源
/// 用法：
/*
with_critical!(G_TX, |tx| {
    tx.do_something();
});

with_critical!(G_RX, |rx| {
    let byte = rx.read();
});
*/
// #[macro_export]
macro_rules! with_critical {
    ($global:expr, |$var:ident| $body:block) => {
        cortex_m::interrupt::free(|cs| {
            if let Some($var) = $global.borrow(cs).borrow_mut().as_mut() {
                $body
            }
        });
    };

    // ([$g1:expr, $g2:expr], |$v1:ident, $v2:ident| $body:block) => {
    //     cortex_m::interrupt::free(|cs| {
    //         let mut __m1 = $g1.borrow(cs).borrow_mut();
    //         let mut __m2 = $g2.borrow(cs).borrow_mut();
    //         if let (Some(ref mut $v1), Some(ref mut $v2)) = (&mut *__m1, &mut *__m2) {
    //             $body
    //         }
    //     });
    // };

    // 同时访问 Option<T> 和 普通类型 T
    ([$opt:expr, $plain:expr], |$o:ident, $p:ident| $body:block) => {
        cortex_m::interrupt::free(|cs| {
            let mut __m1 = $opt.borrow(cs).borrow_mut();
            let mut __m2 = $plain.borrow(cs).borrow_mut();
            if let Some(ref mut $o) = *__m1 {
                let $p = &mut *__m2;
                $body
            }
        });
    };
}


//全局变量
pub static TX: Mutex<RefCell<Option<Tx<USART1>>>> = Mutex::new(RefCell::new(None));
pub static RX: Mutex<RefCell<Option<Rx<USART1>>>> = Mutex::new(RefCell::new(None));
pub static RX_BUFFER: Mutex<RefCell<Vec<u8, 256>>> = Mutex::new(RefCell::new(Vec::new()));


//函数
/// 初始化 USART1，并拆分 tx/rx 放入全局
pub fn init(
    usart: USART1,
    tx_pin:  PA9<Alternate<7>>,
    rx_pin: PA10<Alternate<7>>,
    baud: u32,
    clocks: &stm32f4xx_hal::rcc::Clocks) 
{
    let serial = Serial::new(usart, (tx_pin, rx_pin), Config::default().baudrate(baud.bps()), clocks).unwrap();
    let (tx, mut rx) = serial.split();

    // 启用接收中断
    rx.listen();

    // 使能 USART1 中断
    unsafe {
        cortex_m::peripheral::NVIC::unmask(interrupt::USART1);
    }

    cortex_m::interrupt::free(|cs| {
        TX.borrow(cs).replace(Some(tx));
        RX.borrow(cs).replace(Some(rx));
    });
}

/// 向全局 TX 发送一个字节
pub fn write_byte(byte: u8) {
    cortex_m::interrupt::free(|cs| {
        if let Some(tx) = TX.borrow(cs).borrow_mut().as_mut() {
            //let _ = tx.write(byte);
            nb::block!(tx.write(byte)).ok();
        }
    });
}

/// 向全局 TX 写字符串
pub fn write_str(s: &str) {
    cortex_m::interrupt::free(|cs| {
        if let Some(tx) = TX.borrow(cs).borrow_mut().as_mut() {
            let _ = write!(tx, "{}", s);
        }
    });
}

/// 向全局 TX 发送缓冲区数据
pub fn write_buf(buf: &[u8]) {
    cortex_m::interrupt::free(|cs| {
        if let Some(tx) = TX.borrow(cs).borrow_mut().as_mut() {
            for &b in buf {
                //let _ = tx.write(b);
                nb::block!(tx.write(b)).ok();
            }
        }
    });
}

pub fn write_buf_len(buf: &[u8], len: usize) {
    cortex_m::interrupt::free(|cs| {
        if let Some(tx) = TX.borrow(cs).borrow_mut().as_mut() {
            for &b in buf.iter().take(len) {
                //let _ = tx.write(b);
                nb::block!(tx.write(b)).ok();
            }
        }
    });
}


/// 从 RX 读取一个字节并存入 RX_BUFFER
pub fn store_rx() {
    // cortex_m::interrupt::free(|cs| {
    //     if let Some(rx) = RX.borrow(cs).borrow_mut().as_mut() {
    //         if let Ok(byte) = rx.read() {
    //             let mut buf = RX_BUFFER.borrow(cs).borrow_mut();
    //             let _ = buf.push(byte); // heapless::Vec push
    //         }
    //     }
    // });
    with_critical!([RX, RX_BUFFER], |rx, buf| {
        if let Ok(byte) = rx.read() {
            let _ = buf.push(byte); // heapless::Vec push
        }
    });

}



/// 获取当前缓存数据（复制，不清空）
pub fn peek_buffer() -> heapless::Vec<u8, 256> {
    cortex_m::interrupt::free(|cs| RX_BUFFER.borrow(cs).borrow().clone())
}

/// 清空缓冲区
pub fn clear_buffer() {
    cortex_m::interrupt::free(|cs| RX_BUFFER.borrow(cs).borrow_mut().clear());
}


// USART1 中断处理
#[interrupt]
fn USART1() {
    store_rx();
    // cortex_m::interrupt::free(|cs| {
    //     if let (Some(tx), Some(rx)) = (
    //         TX.borrow(cs).borrow_mut().as_mut(),
    //         RX.borrow(cs).borrow_mut().as_mut(),
    //     ) {
    //         // 读取 RX FIFO
    //         while let Ok(byte) = rx.read() {
    //             let _ = tx.write(byte); // 回显
    //         }
    //     }
    // });
    // with_critical!([TX, RX_BUFFER], |tx, buf| {
    //     if let Some(b) = buf.pop() {
    //         let _ = tx.write(b);
    //     }
    // });
}


