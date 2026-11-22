use des::Des;
use des::cipher::generic_array::GenericArray;
use des::cipher::{BlockEncrypt, KeyInit};

/// Response to the 16-byte VNC authentication challenge.
///
/// RFB uses the password (truncated or zero-padded to 8 bytes) as a DES key
/// with each byte's bit order reversed, a quirk inherited from the original
/// AT&T implementation.
pub fn vnc_auth_response(password: &str, challenge: &[u8; 16]) -> [u8; 16] {
    let mut key = [0u8; 8];
    for (slot, byte) in key.iter_mut().zip(password.bytes()) {
        *slot = byte.reverse_bits();
    }
    let cipher = Des::new_from_slice(&key).expect("DES key is always 8 bytes");
    let mut response = *challenge;
    for block in response.as_chunks_mut::<8>().0 {
        cipher.encrypt_block(GenericArray::from_mut_slice(block));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_uses_bit_reversed_password_bytes() {
        // "password" with each byte's bits reversed, written out by hand.
        let response = vnc_auth_response("password", &[0u8; 16]);
        let block = Des::new_from_slice(&[0x0e, 0x86, 0xce, 0xce, 0xee, 0xf6, 0x4e, 0x26])
            .map(|cipher| {
                let mut block = [0u8; 8];
                cipher.encrypt_block(GenericArray::from_mut_slice(&mut block));
                block
            })
            .unwrap();
        assert_eq!(&response[..8], &block);
        assert_eq!(&response[8..], &block);
    }

    #[test]
    fn long_passwords_are_truncated_to_eight_bytes() {
        let challenge = [7u8; 16];
        assert_eq!(
            vnc_auth_response("password", &challenge),
            vnc_auth_response("password-with-suffix", &challenge)
        );
    }
}
