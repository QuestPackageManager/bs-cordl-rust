use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsStreamCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsStreamCipher", feature = "Org+BouncyCastle+Crypto+Tls+TlsStreamCipher")]
    class TlsStreamCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipher,
        }
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub encryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>,
            pub decryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>,
            pub writeMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
            pub readMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
            pub usesNonce: bool,
        }
        methods {
            virtual(10) fn CheckMac(seqNo: i64, _cordl_type: u8, recBuf: __il::Gc<__il::Il2CppArray<u8>>, recStart: i32, recEnd: i32, calcBuf: __il::Gc<__il::Il2CppArray<u8>>, calcOff: i32, calcLen: i32);
            virtual(9) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, cipherKeySize: i32, usesNonce: bool);
            virtual(11) fn UpdateIV(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, forEncryption: bool, seqNo: i64);
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, cipherKeySize: i32, usesNonce: bool) = ".ctor";
        }
    }
}
