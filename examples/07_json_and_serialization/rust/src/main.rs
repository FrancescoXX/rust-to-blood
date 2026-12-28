use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    pub roles: Vec<String>,
}

pub fn round_trip(user: &User) -> Result<User, serde_json::Error> {
    let encoded = serde_json::to_string(user)?;
    serde_json::from_str(&encoded)
}

fn main() {
    let u = User {
        id: 7,
        name: "Ada".into(),
        active: true,
        bio: Some("Compiler author".into()),
        roles: vec!["admin".into(), "dev".into()],
    };
    println!("{}", serde_json::to_string_pretty(&u).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_round_trip() {
        let u = User {
            id: 42,
            name: "Grace".into(),
            active: true,
            bio: None,
            roles: vec!["engineer".into()],
        };
        let encoded = serde_json::to_string(&u).unwrap();
        assert!(!encoded.contains("bio"));
        let decoded: User = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, u);
    }

    #[test]
    fn test_invalid_json_fails() {
        let res = serde_json::from_str::<User>(r#"{"id": "not_a_number"}"#);
        assert!(res.is_err());
    }
}
