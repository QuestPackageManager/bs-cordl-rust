use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsAeadCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsAeadCipher", feature = "Org+BouncyCastle+Crypto+Tls+TlsAeadCipher")]
    class TlsAeadCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipher,
        }
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub macSize: i32,
            pub record_iv_length: i32,
            pub encryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>,
            pub decryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>,
            pub encryptImplicitNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub decryptImplicitNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub nonceMode: i32,
        }
        consts {
            NONCE_DRAFT_CHACHA20_POLY1305: i32 = 2i32;
            NONCE_RFC5288: i32 = 1i32;
        }
        methods {
            virtual(9) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetAdditionalData(seqNo: i64, _cordl_type: u8, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
            ctor fn New_TlsContext_IAeadBlockCipher_IAeadBlockCipher_i32_i32_0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, cipherKeySize: i32, macSize: i32);
            ctor fn New_i32_1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, cipherKeySize: i32, macSize: i32, nonceMode: i32);
            inst fn _ctor_TlsContext_IAeadBlockCipher_IAeadBlockCipher_i32_i32_0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, cipherKeySize: i32, macSize: i32) = ".ctor";
            inst fn _ctor_i32_1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>, cipherKeySize: i32, macSize: i32, nonceMode: i32) = ".ctor";
        }
    }
}
