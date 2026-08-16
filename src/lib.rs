#![feature(pin_ergonomics)]
// TODO: this is stupid. find the feature that allows specifying self.x as &mut only
#![allow(mutable_transmutes)]

use std::{
    error,
    fmt::{Debug, Display},
    io::{self, Read, Write},
    mem::transmute,
    ops::{AddAssign, Deref, DerefMut},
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

impl<T> PrintableResult<T, ()> for Option<T> {
    fn unwrap_print(self) -> Result<T, ()> {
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

    pub fn next(&mut self) {
        self.ptr += 1;
    }

    pub fn prev(&mut self) {
        if self.ptr > 0 {
            self.ptr -= 1;
        }
    }

    pub fn inc_cell(&mut self) {
        **self = self.wrapping_add(1);
    }

    pub fn dec_cell(&mut self) {
        **self = self.wrapping_sub(1);
    }
}

impl Deref for BrainFuck {
    type Target = u8;

    fn deref(&self) -> &Self::Target {
        &self.tape[self.ptr]
    }
}

impl DerefMut for BrainFuck {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tape[self.ptr]
    }
}

pub struct BrainFucker<Buf: Buffer> {
    bf: BrainFuck,
    // output buffer
    buf: Buf,

    // program instruction ptr
    ptr: usize,
    // TODO: directly use a ref to the actual underlying cell data
    // loops: Vec<&'a u8>,
    loops: Vec<usize>,
}

impl<Buf: Buffer> BrainFucker<Buf> {
    pub fn new(buf: Buf) -> Self {
        Self {
            bf: BrainFuck::new(),
            buf,

            ptr: 0,
            loops: Vec::new(),
        }
    }

    pub fn output(&mut self, f: &mut impl Buffer) -> Result<(), io::Error> {
        f.write(*self.bf)
    }

    pub fn input(&mut self, input: u8) {
        *self.bf = input;
    }

    pub fn ent_loop(&mut self) {
        self.loops
            .push(self.ptr);
    }

    pub fn end_loop(&mut self) -> Option<()> {
        let l = *self
            .loops
            .last()?;
        if l != 0 {
            self.ptr = l;
        }

        Some(())
    }
}

// pub enum BufferMode {
//     Immediate,
//     Buffered,
// }

pub trait Buffer {
    fn write(&mut self, buf: u8) -> io::Result<()>;

    fn flush(&mut self) -> io::Result<()>;
}

pub struct BufferedBuffer<const N: usize> {
    buffer: [u8; N],
    pos: usize,
}

impl<const N: usize> BufferedBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [0; N],
            pos: 0,
        }
    }
}

// TODO: return err and remove &mut selfs, remove addassign
impl<const N: usize> AddAssign<u8> for BufferedBuffer<N> {
    fn add_assign(&mut self, rhs: u8) {
        _ = self
            .write(rhs)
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

impl<const N: usize> Buffer for BufferedBuffer<N> {
    fn write(&mut self, buf: u8) -> io::Result<()> {
        self.buffer[self.pos] = buf;
        self.pos += 1;
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&self.buffer)
    }
}

pub struct ImmediateBuffer {}

impl ImmediateBuffer {
    pub fn new() -> Self {
        Self {}
    }
}

impl AddAssign<u8> for ImmediateBuffer {
    fn add_assign(&mut self, rhs: u8) {
        let mut stdout = io::stdout().lock();
        _ = stdout
            .write_all(&[rhs])
            .unwrap_print();
    }
}

impl Buffer for ImmediateBuffer {
    fn write(&mut self, buf: u8) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&[buf])
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Debug)]
pub struct ErrorDetail {
    ptr: usize,
    tkn: char,
}

#[derive(Debug)]
pub enum Error {
    UnknownToken(ErrorDetail),
    EndingUnopenedLoop(ErrorDetail),
    ReadError(ErrorDetail),
    OutputError(ErrorDetail, io::Error),
    FlushError(io::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl error::Error for Error {}

// Drop for checking if all loops are closed
pub trait BrainFuckRunner {
    fn run(&mut self, input: &str) -> Result<(), Vec<Error>>;
}

// terminal io impl
impl<Buf: Buffer> BrainFuckRunner for BrainFucker<Buf> {
    fn run(&mut self, input: &str) -> Result<(), Vec<Error>> {
        let chrs: Vec<_> = input
            .chars()
            .collect();

        let mut errs = Vec::new();

        while self.ptr != chrs.len() - 1 {
            let ptr = self.ptr;
            let tkn = chrs[ptr];
            match tkn {
                '+' => {
                    self.bf
                        .next();
                }
                '-' => {
                    self.bf
                        .prev();
                }
                '>' => {
                    self.bf
                        .inc_cell();
                }
                '<' => {
                    self.bf
                        .dec_cell();
                }
                '[' => {
                    self.ent_loop();
                }
                ']' => {
                    self.end_loop();
                }
                '.' => unsafe {
                    let buf: &mut Buf = transmute(&self.buf);
                    match self
                        .output(buf)
                        .unwrap_print()
                    {
                        Ok(_) => (),
                        Err(e) => errs.push(Error::OutputError(
                            ErrorDetail {
                                ptr,
                                tkn,
                            },
                            e,
                        )),
                    };
                },
                ',' => {
                    let mut stdin = io::stdin().lock();
                    let mut buf = [0u8; 1];
                    if let Ok(_) = stdin
                        .read_exact(&mut buf)
                        .unwrap_print()
                        && let Some(i) = buf.get(0)
                    {
                        self.input(*i);
                    } else {
                        errs.push(Error::ReadError(ErrorDetail {
                            ptr,
                            tkn,
                        }))
                    }
                }
                _ => errs.push(Error::UnknownToken(ErrorDetail {
                    ptr,
                    tkn,
                })),
            }

            self.ptr += 1;
        }

        match self
            .buf
            .flush()
            .unwrap_print()
        {
            Ok(_) => (),
            Err(e) => errs.push(Error::FlushError(e)),
        }

        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

impl<Buf: Buffer> Drop for BrainFucker<Buf> {
    fn drop(&mut self) {
        _ = self
            .buf
            .flush()
    }
}
