use std::{
    fmt::Display,
    io::Write,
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

impl<Mode: BufferMode> BrainFucker<Mode>
where
    Buffer<Mode>: AddAssign<char>,
{
    pub fn new() -> Self {
        Self {
            bf: BrainFuck::new(),
            buf: Buffer::new(),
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
pub struct Buffered;
impl BufferMode for Buffered {}

// #[derive(Default)]
// TODO: use trait instead
pub struct Buffer<Mode: BufferMode> {
    buf: Vec<char>,

    _marker: std::marker::PhantomData<Mode>,
}

impl<Mode: BufferMode> Buffer<Mode> {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }
}

impl Write for Buffer<Buffered> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        buf.iter()
            .for_each(|b| {
                self.buf
                    .push(*b as char)
            });
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.buf
            .iter()
            .for_each(|c| print!("{c}"));
        self.buf
            .clear();
        Ok(())
    }
}

impl AddAssign<char> for Buffer<Buffered> {
    fn add_assign(&mut self, rhs: char) {
        self.buf
            .push(rhs);
    }
}

impl Display for Buffer<Buffered> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.buf
            .iter()
            .for_each(|c| {
                write!(f, "{c}").unwrap();
            });
        Ok(())
    }
}

// impl Drop for Buffer<Buffered> {
//     fn drop(&mut self) {
//         // SAFETY: `self` is pinned till after dropped.
//         unsafe { Drop::pin_drop(std::pin::Pin::new_unchecked(self)) }
//     }
// }

impl AddAssign<char> for Buffer<Immediate> {
    fn add_assign(&mut self, rhs: char) {
        self.buf
            .push(rhs);
    }
}
