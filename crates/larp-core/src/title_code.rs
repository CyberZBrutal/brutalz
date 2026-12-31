//! The title's code named without its bytes.
//!
//! What we change in the title's code is compared first, so that another build is refused and
//! not broken. None of the title's bytes are kept in this repository for that: a [`Code`] is the
//! length of the code and its FNV-1a (64-bit), and [`Code::of`] is where one comes from. Whoever
//! needs the bytes themselves (a hook that moves them, a patch that changes one of them) reads
//! them where they are, once they are known to be the ones expected.
//!
//! From Mandy by OreoFR (GPL-3.0-or-later; `01b160811`, `crates/leonida-core/src/title_code.rs`), without its search by shape.

/// FNV-1a, 64-bit.
pub const fn fnv1a(bytes: &[u8]) -> u64 {
    fnv1a_on(0xcbf2_9ce4_8422_2325, bytes, 0, bytes.len())
}

/// The FNV-1a that was `hash`, over `len` more bytes: those of `bytes` from `at`.
const fn fnv1a_on(mut hash: u64, bytes: &[u8], at: usize, len: usize) -> u64 {
    let mut i = at;
    while i < at + len {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    hash
}

/// Code of the title known by its length and its [`fnv1a`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code {
    len: usize,
    fnv: u64,
}

impl Code {
    pub const fn new(len: usize, fnv: u64) -> Self {
        Self { len, fnv }
    }

    /// The code `bytes` is.
    pub const fn of(bytes: &[u8]) -> Self {
        Self { len: bytes.len(), fnv: fnv1a(bytes) }
    }

    /// How many bytes it is.
    pub const fn length(&self) -> usize {
        self.len
    }

    /// Whether `found` is it.
    pub fn is(&self, found: &[u8]) -> bool {
        found.len() == self.len && fnv1a(found) == self.fnv
    }

    /// The bytes at `at`, if they are this code.
    ///
    /// # Safety
    /// [`Code::length`] bytes can be read at `at`.
    pub unsafe fn read(&self, at: usize) -> Option<Vec<u8>> {
        // SAFETY: this function's contract.
        let found = unsafe { std::slice::from_raw_parts(at as *const u8, self.len) };
        self.is(found).then(|| found.to_vec())
    }
}

/// For tests that check a table of places against the player's own copy of the title: the
/// executable `LARP_GAME_DIR` names (its folder or the file), read; `None` (and a line that
/// says the test is skipped) without one.
#[doc(hidden)]
pub fn player_copy() -> Option<Vec<u8>> {
    let Some(game) = std::env::var_os("LARP_GAME_DIR").map(std::path::PathBuf::from) else {
        println!("SKIP: LARP_GAME_DIR is not set");
        return None;
    };
    let exe = if game.is_dir() { game.join("game_scarlett_master.exe") } else { game };
    let file = std::fs::read(&exe).ok();
    if file.is_none() {
        println!("SKIP: {} cannot be read", exe.display());
    }
    file
}

/// For the same tests: the `len` bytes at `rva` of the executable `file`, by its section table.
#[doc(hidden)]
pub fn in_file(file: &[u8], rva: usize, len: usize) -> Option<&[u8]> {
    let word = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize);
    let half = |at: usize| word(at).map(|w| w & 0xFFFF);
    let pe = word(0x3C)?;
    let sections = pe + 24 + half(pe + 20)?;
    (0..half(pe + 6)?).find_map(|n| {
        let at = sections + n * 40;
        let (start, size, from) = (word(at + 12)?, word(at + 16)?, word(at + 20)?);
        let inside = rva >= start && rva + len <= start + size;
        inside.then(|| file.get(from + rva - start..from + rva - start + len))?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_published_one() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn any_other_byte_or_length_is_refused() {
        let ours = [0x90u8, 0x48, 0x31, 0xC0, 0xC3, 0xCC];
        let code = Code::of(&ours);
        assert!(code.is(&ours) && !code.is(&ours[..5]));
        for at in 0..ours.len() {
            let mut other = ours;
            other[at] ^= 1;
            assert!(!code.is(&other));
        }
    }
}
