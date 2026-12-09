use std::net::SocketAddr;
use std::str::FromStr;

use derive_more::{Deref, Display};

use crate::freenet_node;

#[derive(Debug, Clone, PartialEq, Eq, Deref, Display)]
pub struct Gateway(String);

impl FromStr for Gateway {
    type Err = freenet_node::Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let Some((address, public_key)) = raw.split_once(',') else {
            return Err(freenet_node::Error::InvalidGateway);
        };
        let is_hex =
            public_key.len() == 64 && public_key.bytes().all(|byte| byte.is_ascii_hexdigit());
        if address.parse::<SocketAddr>().is_ok() && is_hex {
            Ok(Self(raw.to_owned()))
        } else {
            Err(freenet_node::Error::InvalidGateway)
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::freenet_node;

    const VALID: &str =
        "127.0.0.1:31337,0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn test_usage() {
        let gateway = VALID
            .parse::<freenet_node::Gateway>()
            .expect("valid gateway");
        assert_eq!(gateway.to_string(), VALID);
    }

    #[rstest]
    #[case("")]
    #[case("127.0.0.1:31337")]
    #[case("not-an-address,0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")]
    #[case("127.0.0.1:31337,short")]
    #[case("127.0.0.1:31337,0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdeg")]
    fn rejects_invalid_entries(#[case] raw: &str) {
        assert!(raw.parse::<freenet_node::Gateway>().is_err(), "{raw}");
    }
}
