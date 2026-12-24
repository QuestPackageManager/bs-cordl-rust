use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsCipher", feature = "Org+BouncyCastle+Crypto+Tls+TlsCipher")]
    interface TlsCipher, contract = TlsCipher_Methods {
        methods {
            virtual(2) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
        }
    }
}
