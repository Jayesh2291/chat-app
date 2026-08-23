use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey, Algorithm};
use serde::{Serialize, Deserialize};
use std::env;
use std::sync::OnceLock;
use std::time::SystemTime;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // subject (username or user ID)
    pub exp: usize,   // expiration time (in seconds)
}

static SECRET_KEY: OnceLock<Vec<u8>> = OnceLock::new();

fn secret_key() -> &'static [u8] {
    SECRET_KEY
        .get_or_init(|| match env::var("JWT_SECRET") {
            Ok(key) if !key.is_empty() => key.into_bytes(),
            _ => {
                eprintln!(
                    "WARNING: JWT_SECRET not set, falling back to an insecure default. \
                     Set JWT_SECRET in backend/.env for any non-local use."
                );
                b"my_secret_key".to_vec()
            }
        })
        .as_slice()
}

// Hash a password
pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, DEFAULT_COST)
}

// Verify a password
pub fn verify_password(hashed_password: &str, password: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(password, hashed_password)
}

// Generate a JWT token
pub fn generate_jwt(username: &str) -> String {
    let expiration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs() + 3600;  // Token valid for 1 hour

    let claims = Claims {
        sub: username.to_string(),
        exp: expiration as usize,
    };

    let header = Header::new(Algorithm::HS256);
    let encoding_key = EncodingKey::from_secret(secret_key());

    encode(&header, &claims, &encoding_key).unwrap()
}

// Decode a JWT token and validate it
pub fn decode_jwt(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let decoding_key = DecodingKey::from_secret(secret_key());
    let validation = Validation::new(Algorithm::HS256);

    decode::<Claims>(token, &decoding_key, &validation).map(|data| data.claims)
}
