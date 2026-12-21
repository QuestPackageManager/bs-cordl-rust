use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsNullCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsNullCipher", feature = "Org+BouncyCastle+Crypto+Tls+TlsNullCipher")]
    class TlsNullCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipher,
        }
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub writeMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
            pub readMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
        }
        methods {
            virtual(9) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
            ctor fn New_IDigest_IDigest1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_TlsContext0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            inst fn _ctor_IDigest_IDigest1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_TlsContext0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>) = ".ctor";
        }
    }
}
