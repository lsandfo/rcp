use sha2::{Digest, Sha256};

// get_hash takes a password / pin as &str and return it as u8 array, with a length of 32 bytes
#[allow(dead_code)]
fn get_hash(passwd: &str) -> [u8; 32] {
    Sha256::digest(passwd).into()
}

#[cfg(test)]
mod testing {
    use super::*;

    #[test]
    fn test_hash() {
        let test_hash: String = get_hash("Test")
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        assert_eq!(
            "532eaabd9574880dbf76b9b8cc00832c20a6ec113d682299550d7a6e0f345e25",
            test_hash
        );
    }
}
