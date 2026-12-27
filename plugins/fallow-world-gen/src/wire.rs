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

    /// A number in as few bytes as it needs, 7 bits each, the low ones first.
    pub(crate) fn var(&mut self, mut v: u32) {
        while v >= 0x80 {
            self.0.push(v.to_le_bytes()[0] | 0x80);
            v >>= 7;
        }
        self.0.push(v.to_le_bytes()[0]);
    }

    /// Values that repeat: how many differ, each once, and then for each value its place
    /// among them.
    pub(crate) fn palette(&mut self, values: impl Iterator<Item = u32>) -> Vec<u32> {
        let mut palette = Vec::new();
        for v in values {
            if !palette.contains(&v) {
                palette.push(v);
            }
        }
        self.var(u32::try_from(palette.len()).unwrap_or(u32::MAX));
        for &v in &palette {
            self.var(v);
        }
        palette
    }

    /// `values` as runs of one value. The reader knows how many values there are.
    pub(crate) fn runs(&mut self, values: &[u32]) {
        let palette = self.palette(values.chunk_by(|a, b| a == b).map(|run| run[0]));
        // One value alone needs no runs.
        if palette.len() < 2 {
            return;
        }
        self.run_places(values, |v| place(&palette, v));
    }

    /// The part of [`Self::runs`] after the palette: the length of each run of `values`,
    /// and the place of its value among those of the palette.
    pub(crate) fn run_places<T: PartialEq + Copy>(
        &mut self,
        values: &[T],
        place: impl Fn(T) -> u32,
    ) {
        for run in values.chunk_by(|a, b| a == b) {
            self.var(u32::try_from(run.len()).unwrap_or(u32::MAX));
            self.var(place(run[0]));
        }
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

/// The place of `v` in `palette`, which holds it.
pub(crate) fn place(palette: &[u32], v: u32) -> u32 {
    let at = palette.iter().position(|&held| held == v);
    u32::try_from(at.unwrap_or_default()).unwrap_or_default()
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

    pub(crate) fn var(&mut self) -> Option<u32> {
        let mut value = 0;
        for shift in (0..32).step_by(7) {
            let byte = self.u8()?;
            value |= u32::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Some(value);
            }
        }
        None
    }

    /// The values of [`Writer::palette`].
    pub(crate) fn palette(&mut self) -> Option<Vec<u32>> {
        (0..self.var()?).map(|_| self.var()).collect()
    }

    /// Fills `values` with what [`Writer::runs`] wrote.
    pub(crate) fn runs(&mut self, values: &mut [u32]) -> Option<()> {
        let palette = self.palette()?;
        if let [only] = palette[..] {
            values.fill(only);
            return Some(());
        }
        self.run_places(values, |at| palette.get(at).copied())
    }

    /// Fills `values` with what [`Writer::run_places`] wrote; `value` gives the value at a
    /// place of the palette.
    pub(crate) fn run_places<T: Copy>(
        &mut self,
        values: &mut [T],
        value: impl Fn(usize) -> Option<T>,
    ) -> Option<()> {
        let mut filled = 0_usize;
        while filled < values.len() {
            let len = usize::try_from(self.var()?).ok()?;
            let end = filled.checked_add(len)?;
            let value = value(usize::try_from(self.var()?).ok()?)?;
            values.get_mut(filled..end)?.fill(value);
            filled = end;
        }
        Some(())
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

#[cfg(test)]
mod tests {
    use super::{Reader, Writer};

    #[test]
    fn runs_read_back_and_cut_bytes_do_not() {
        for values in [
            vec![7; 4096],
            (0..4096).map(|i| i / 3 % 300 * 500).collect(),
            vec![u32::MAX, 0, 0, 128, 127],
        ] {
            let mut to = Writer::default();
            to.runs(&values);
            let mut read = vec![1; values.len()];
            assert_eq!(Reader(&to.0).runs(&mut read), Some(()));
            assert_eq!(read, values);
            assert_eq!(Reader(&to.0[..to.0.len() - 1]).runs(&mut read), None);
        }
    }
}
