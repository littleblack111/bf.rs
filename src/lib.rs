use std::{
    io::{self, Write},
    ops::{AddAssign, Deref, DerefMut},
};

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

pub struct BrainFucker<Mode: BufferMode> {
    bf: BrainFuck,
    buf: Buffer<Mode>,
}

impl<BufMode: BufferMode> BrainFucker<BufMode>
where
    Buffer<BufMode>: AddAssign<char>,
{
    pub fn new(buffermode: BufMode) -> Self {
        Self {
            bf: BrainFuck::new(),
            buf: Buffer::new(buffermode),
        }
    }

    pub fn output(&mut self) -> &mut Self {
        self.buf += self
            .bf
            .tape[self
            .bf
            .ptr] as char;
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

impl<Mode: BufferMode> Deref for BrainFucker<Mode> {
    type Target = BrainFuck;

    fn deref(&self) -> &Self::Target {
        &self.bf
    }
}

impl<Mode: BufferMode> DerefMut for BrainFucker<Mode> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.bf
    }
}

// pub enum BufferMode {
//     Immediate,
//     Buffered,
// }

pub trait BufferMode {}

pub struct Immediate;
impl BufferMode for Immediate {}
pub struct Buffered(Vec<u8>);
impl BufferMode for Buffered {}
impl Deref for Buffered {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Buffered {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

// #[derive(Default)]
// TODO: use trait instead
pub struct Buffer<Mode: BufferMode> {
    buf: Mode,
}

impl<Mode: BufferMode> Buffer<Mode> {
    pub fn new(mode: Mode) -> Self {
        Self {
            buf: mode,
        }
    }

    pub fn direct_write(&mut self, buf: &[u8]) -> std::io::Result<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(buf)?;
        stdout.flush()?;
        Ok(())
    }
}

impl Write for Buffer<Buffered> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.direct_write(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let mut stdout = io::stdout().lock();
        for c in self
            .buf
            .iter()
        {
            stdout.write_all(&[*c])?
        }
        stdout.flush()?;
        self.buf
            .clear();
        Ok(())
    }
}

impl AddAssign<u8> for Buffer<Buffered> {
    fn add_assign(&mut self, rhs: u8) {
        self.buf
            .push(rhs);
    }
}

// impl Drop for Buffer<Buffered> {
//     fn drop(&mut self) {
//         // SAFETY: `self` is pinned till after dropped.
//         unsafe { Drop::pin_drop(std::pin::Pin::new_unchecked(self)) }
//     }
// }

impl AddAssign<u8> for Buffer<Immediate> {
    fn add_assign(&mut self, rhs: u8) {
        let mut stdout = io::stdout().lock();
        _ = stdout.write_all(&[rhs]);
        _ = stdout.flush();
    }
}
