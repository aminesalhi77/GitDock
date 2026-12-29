/// FNV-1a 64-bit. Stable across GitDock versions for a given (kind, path) pair.
pub fn stable_id(kind: &str, path: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in kind.as_bytes().iter().copied().chain([0]).chain(path.as_bytes().iter().copied()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_across_calls() {
        let a = stable_id("repo", "/tmp/foo");
        let b = stable_id("repo", "/tmp/foo");
        assert_eq!(a, b);
        assert_ne!(a, stable_id("binary", "/tmp/foo"));
        assert_eq!(a.len(), 16);
    }
}
