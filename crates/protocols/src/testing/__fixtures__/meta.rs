use vocabulary;

#[must_use]
pub const fn meta(lamport: u32, author: u16) -> vocabulary::OpMeta {
    vocabulary::OpMeta {
        lamport,
        author: vocabulary::Author(author),
    }
}

#[cfg(test)]
mod tests {
    use super::meta;
    use vocabulary;

    #[test]
    fn test_usage() {
        let op_meta = meta(3, 2);
        assert_eq!(op_meta.lamport, 3);
        assert_eq!(op_meta.author, vocabulary::Author(2));
    }
}
