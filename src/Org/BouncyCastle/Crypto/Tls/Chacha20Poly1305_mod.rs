use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+Chacha20Poly1305")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "Chacha20Poly1305", feature = "Org+BouncyCastle+Crypto+Tls+Chacha20Poly1305")]
    class Chacha20Poly1305: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipher,
        }
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub encryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::ChaCha7539Engine>,
            pub decryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::ChaCha7539Engine>,
            pub encryptIV: __il::Gc<__il::Il2CppArray<u8>>,
            pub decryptIV: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(11) fn CalculateNonce(seqNo: i64, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(13) fn CalculateRecordMac(macKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, additionalData: __il::Gc<__il::Il2CppArray<u8>>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn GenerateRecordMacKey(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            virtual(16) fn GetAdditionalData(seqNo: i64, _cordl_type: u8, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
            virtual(10) fn InitRecord(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>, forEncryption: bool, seqNo: i64, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            virtual(14) fn UpdateRecordMacLength(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, len: i32);
            virtual(15) fn UpdateRecordMacText(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>) = ".ctor";
        }
    }
}
