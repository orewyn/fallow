//! The bytes of the values that the copies of a generator share. They are read by the plugin
//! that wrote them, so there is no version; bytes that do not read are computed again.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::Compound;
use orewyn::chunks::tag::binary;

/// Writes values one after the other.
#[derive(Default)]
pub(crate) struct Writer(pub(crate) Vec<u8>);

impl Writer {
    pub(crate) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    pub(crate) fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub(crate) fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub(crate) fn i64(&mut self, v: i64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub(crate) fn len(&mut self, v: usize) {
        // Nothing here comes near 4 GiB: a copy has 512 MiB.
        self.u32(u32::try_from(v).unwrap_or(u32::MAX));
    }

    pub(crate) fn pos(&mut self, pos: [i32; 3]) {
        for v in pos {
            self.i32(v);
        }
    }

    pub(crate) fn str(&mut self, v: &str) {
        self.len(v.len());
        self.0.extend_from_slice(v.as_bytes());
    }

    pub(crate) fn compound(&mut self, v: &Compound) {
        let bytes = binary::write(v);
        self.len(bytes.len());
        self.0.extend_from_slice(&bytes);
    }

    pub(crate) fn list<T>(
        &mut self,
        items: impl ExactSizeIterator<Item = T>,
        mut one: impl FnMut(&mut Self, T),
    ) {
        self.len(items.len());
        for item in items {
            one(self, item);
        }
    }
}

/// Reads what [`Writer`] wrote; `None` when the bytes end early or make no sense.
pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    pub(crate) fn u8(&mut self) -> Option<u8> {
        self.array::<1>().map(|[v]| v)
    }

    pub(crate) fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn i32(&mut self) -> Option<i32> {
        self.array().map(i32::from_le_bytes)
    }

    pub(crate) fn i64(&mut self) -> Option<i64> {
        self.array().map(i64::from_le_bytes)
    }

    pub(crate) fn len(&mut self) -> Option<usize> {
        usize::try_from(self.u32()?).ok()
    }

    pub(crate) fn pos(&mut self) -> Option<[i32; 3]> {
        Some([self.i32()?, self.i32()?, self.i32()?])
    }

    pub(crate) fn str(&mut self) -> Option<String> {
        let len = self.len()?;
        String::from_utf8(self.take(len)?.to_vec()).ok()
    }

    pub(crate) fn compound(&mut self) -> Option<Compound> {
        let len = self.len()?;
        binary::read(self.take(len)?).ok()
    }

    pub(crate) fn list<T, C: FromIterator<T>>(
        &mut self,
        mut one: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<C> {
        (0..self.len()?).map(|_| one(self)).collect()
    }
}
