use anyhow::Result;
use aws_lc_rs::kem::{Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_768};

fn main() -> Result<()> {
    // Alice keeps the decapsulation key private and publishes the encapsulation key.
    let alice_private = DecapsulationKey::generate(&ML_KEM_768)?;
    let alice_public = alice_private.encapsulation_key()?.key_bytes()?;

    // Bob receives Alice's public key bytes and encapsulates a fresh shared secret.
    let bob_view = EncapsulationKey::new(&ML_KEM_768, alice_public.as_ref())?;
    let (ciphertext, bob_secret) = bob_view.encapsulate()?;

    // Alice receives the ciphertext bytes and recovers the same secret.
    let received = Ciphertext::from(ciphertext.as_ref());
    let alice_secret = alice_private.decapsulate(received)?;

    assert_eq!(alice_secret.as_ref(), bob_secret.as_ref());
    println!(
        "public key {} bytes, ciphertext {} bytes, shared secret {} bytes",
        alice_public.as_ref().len(),
        ciphertext.as_ref().len(),
        bob_secret.as_ref().len()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_fips_203() -> Result<()> {
        let private = DecapsulationKey::generate(&ML_KEM_768)?;
        let public = private.encapsulation_key()?;
        let (ciphertext, secret) = public.encapsulate()?;
        assert_eq!(public.key_bytes()?.as_ref().len(), 1184);
        assert_eq!(ciphertext.as_ref().len(), 1088);
        assert_eq!(secret.as_ref().len(), 32);
        Ok(())
    }

    #[test]
    fn tampered_ciphertext_yields_a_different_secret() -> Result<()> {
        let private = DecapsulationKey::generate(&ML_KEM_768)?;
        let (ciphertext, secret) = private.encapsulation_key()?.encapsulate()?;
        let mut tampered = ciphertext.as_ref().to_vec();
        tampered[0] ^= 1;
        let recovered = private.decapsulate(Ciphertext::from(tampered.as_slice()))?;
        assert_ne!(recovered.as_ref(), secret.as_ref());
        Ok(())
    }
}
