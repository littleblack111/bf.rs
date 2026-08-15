#![feature(pin_ergonomics)]

use std::{
    fmt::Debug,
    io::{self, Write},
    ops::AddAssign,
};

pub trait PrintableResult<T, E> {
    fn unwrap_print(self) -> Result<T, E>;
}

impl<T, E: Debug> PrintableResult<T, E> for Result<T, E> {
    fn unwrap_print(self) -> Result<T, E> {
        print!("BF Interpreter error");
        let r = unwrap_print::PrintableResult::unwrap_print(self);
        println!();
        r
    }
}

pub struct BrainFuck {
    tape: Vec<u8>,
    ptr: usize,
}

impl BrainFuck {
    pub fn new() -> Self {
        Self {
            tape: Vec::new(),
            ptr: 0,
        }
    }

    pub fn inc_ptr(&mut self) -> &mut Self {
        self.ptr += 1;
        self
    }

    pub fn dec_ptr(&mut self) -> &mut Self {
        if self.ptr > 0 {
            self.ptr -= 1;
        }
        self
    }

    pub fn inc_cell(&mut self) -> &mut Self {
        self.tape[self.ptr] = self.tape[self.ptr].wrapping_add(1);
        self
    }

    pub fn dec_cell(&mut self) -> &mut Self {
        self.tape[self.ptr] = self.tape[self.ptr].wrapping_sub(1);
        self
    }
}

pub struct BrainFucker<Buf: Buffer> {
    bf: BrainFuck,
    buf: Buf,
}

impl<Buf: Buffer> BrainFucker<Buf> {
    pub fn new(buf: Buf) -> Self {
        Self {
            bf: BrainFuck::new(),
            buf,
        }
    }

    pub fn output(&mut self) -> &mut Self {
        self.buf += self
            .bf
            .tape[self
            .bf
            .ptr];
        self
    }

    pub fn input(&mut self, input: u8) -> &mut Self {
        self.bf
            .tape[self
            .bf
            .ptr] = input;
        self
    }
}

// pub enum BufferMode {
//     Immediate,
//     Buffered,
// }

pub trait Buffer: AddAssign<u8> + Write {}

pub struct BufferedBuffer<const N: usize> {
    buffer: [u8; N],
    pos: usize,
}

// FIXME
impl<const N: usize> BufferedBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [0; N],
            pos: 0,
        }
    }
}

impl<const N: usize> Write for BufferedBuffer<N> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut len: usize = 0;
        buf.iter()
            .for_each(|b| {
                self.buffer[self.pos] = *b;
                self.pos += 1;
                len += 1;
            });
        Ok(len)
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&self.buffer)
    }
}

impl<const N: usize> AddAssign<u8> for BufferedBuffer<N> {
    fn add_assign(&mut self, rhs: u8) {
        _ = self
            .write(&[rhs])
            .unwrap_print();
    }
}

impl<const N: usize> Drop for BufferedBuffer<N> {
    fn drop(&mut self) {
        _ = self
            .flush()
            .unwrap_print();
    }
}

impl<const N: usize> Buffer for BufferedBuffer<N> {}

pub struct ImmediateBuffer {}

impl ImmediateBuffer {
    pub fn new() -> Self {
        Self {}
    }
}

impl Write for ImmediateBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut stdout = io::stdout().lock();
        stdout.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl AddAssign<u8> for ImmediateBuffer {
    fn add_assign(&mut self, rhs: u8) {
        _ = self
            .write(&[rhs])
            .unwrap_print();
    }
}

impl Buffer for ImmediateBuffer {}
