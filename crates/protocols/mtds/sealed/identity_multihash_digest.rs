pub fn identity_multihash_digest(bytes: &[u8]) -> Option<&[u8]> {
    let code = *bytes.first()?;
    if code != 0 {
        return None;
    }
    let len = usize::from(*bytes.get(1)?);
    let digest = bytes.get(2..2_usize.checked_add(len)?)?;
    if 2_usize.checked_add(len)? != bytes.len() {
        return None;
    }
    Some(digest)
}

#[cfg(test)]
mod tests {
    use super::identity_multihash_digest;

    #[test]
    fn test_usage() {
        assert!(identity_multihash_digest(&[]).is_none());
        assert_eq!(
            identity_multihash_digest(&[0, 2, 1, 2]),
            Some([1_u8, 2].as_slice())
        );
    }
}
