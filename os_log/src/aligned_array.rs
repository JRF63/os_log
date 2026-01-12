/// A 16-byte aligned fixed-size array.
#[repr(align(16))]
pub struct AlignedArray<const N: usize>([u8; N]);

impl<const N: usize> std::ops::Deref for AlignedArray<N> {
    type Target = [u8; N];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const N: usize> std::ops::DerefMut for AlignedArray<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

// Unused. This is just to silence clippy.
impl<const N: usize> Default for AlignedArray<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> AlignedArray<N> {
    /// Creates an uninitialized buffer. This NEEDS to be filled in afterwards.
    pub const fn new() -> Self {
        let array = std::mem::MaybeUninit::uninit();
        Self(unsafe { array.assume_init() })
    }
}
