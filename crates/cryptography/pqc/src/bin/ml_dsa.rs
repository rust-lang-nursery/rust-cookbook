use anyhow::Result;
use aws_lc_rs::signature::{
    KeyPair, ML_DSA_65, ML_DSA_65_SIGNING, PqdsaKeyPair, UnparsedPublicKey,
};

fn main() -> Result<()> {
    let key_pair = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?;

    let message = b"Legitimate and important message.";
    let mut signature = vec![0; ML_DSA_65_SIGNING.signature_len()];
    key_pair.sign(message, &mut signature)?;

    // The verifier only needs the public key bytes and the algorithm.
    let public_key_bytes = key_pair.public_key().as_ref();
    let public_key = UnparsedPublicKey::new(&ML_DSA_65, public_key_bytes);
    public_key.verify(message, &signature)?;

    assert!(public_key.verify(b"Tampered message.", &signature).is_err());
    println!(
        "public key {} bytes, signature {} bytes",
        public_key_bytes.len(),
        signature.len()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_fips_204() -> Result<()> {
        let key_pair = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?;
        assert_eq!(key_pair.public_key().as_ref().len(), 1952);
        assert_eq!(ML_DSA_65_SIGNING.signature_len(), 3309);
        Ok(())
    }

    #[test]
    fn rejects_a_signature_from_another_key() -> Result<()> {
        let signer = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?;
        let other = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?;
        let mut signature = vec![0; ML_DSA_65_SIGNING.signature_len()];
        signer.sign(b"message", &mut signature)?;
        let wrong_key = UnparsedPublicKey::new(&ML_DSA_65, other.public_key().as_ref());
        assert!(wrong_key.verify(b"message", &signature).is_err());
        Ok(())
    }
}
