//! Building `AudioBufferList`s, which have a variable length

use objc2_core_audio_types::{AudioBuffer, AudioBufferList};
use std::{mem::offset_of, ptr::NonNull};

/// Memory for an `AudioBufferList` of up to a fixed number of buffers
///
/// Filling it again within its capacity doesn't allocate, so it can be reused
/// on a render thread
pub(crate) struct BufferList {
    /// Eight bytes at a time, so it's aligned for the pointers in the list
    storage: Vec<u64>,
    capacity: usize,
}

impl BufferList {
    /// Makes room for `capacity` buffers
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        // The list always has room for one
        let capacity = capacity.max(1);
        let size = offset_of!(AudioBufferList, mBuffers) + capacity * size_of::<AudioBuffer>();
        Self {
            storage: vec![0; size.div_ceil(size_of::<u64>())],
            capacity,
        }
    }

    /// Writes `buffers` into the list, and returns a pointer to it
    ///
    /// Buffers past the capacity are left out
    /// The pointer is valid until the list is filled again or dropped
    pub(crate) fn fill(
        &mut self,
        buffers: impl Iterator<Item = AudioBuffer>,
    ) -> NonNull<AudioBufferList> {
        let list: *mut AudioBufferList = self.storage.as_mut_ptr().cast();
        let mut count = 0;

        // The storage has room for `capacity` buffers after the header, and is
        // aligned for them
        unsafe {
            let first: *mut AudioBuffer = (&raw mut (*list).mBuffers).cast();
            for buffer in buffers.take(self.capacity) {
                first.add(count).write(buffer);
                count += 1;
            }
            (&raw mut (*list).mNumberBuffers).write(count as u32);
            NonNull::new_unchecked(list)
        }
    }

    /// The bytes of the list, as far as it's filled
    pub(crate) fn bytes(&self) -> Vec<u8> {
        let count = self.storage[0].to_ne_bytes();
        let count = u32::from_ne_bytes([count[0], count[1], count[2], count[3]]) as usize;
        let size = offset_of!(AudioBufferList, mBuffers) + count.max(1) * size_of::<AudioBuffer>();
        self.storage
            .iter()
            .flat_map(|word| word.to_ne_bytes())
            .take(size)
            .collect()
    }
}
