use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsBlockCipher", feature = "Org+BouncyCastle+Crypto+Tls+TlsBlockCipher")]
    class TlsBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipher,
        }
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub randomData: __il::Gc<__il::Il2CppArray<u8>>,
            pub useExplicitIV: bool,
            pub encryptThenMac: bool,
            pub encryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub decryptCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub mWriteMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
            pub mReadMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>,
        }
        methods {
            virtual(12) fn CheckPaddingConstantTime(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, blockSize: i32, macSize: i32) -> i32;
            virtual(13) fn ChooseExtraPadBlocks(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, max: i32) -> i32;
            virtual(11) fn DecodeCiphertext(seqNo: i64, _cordl_type: u8, ciphertext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn EncodePlaintext(seqNo: i64, _cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn GetPlaintextLimit(ciphertextLimit: i32) -> i32;
            virtual(14) fn LowestBitSet(x: i32) -> i32;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, cipherKeySize: i32);
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, clientWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, serverWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, clientWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, serverWriteDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, cipherKeySize: i32) = ".ctor";
            virtual(8) fn get_ReadMac() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>;
            virtual(7) fn get_WriteMac() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsMac>;
        }
    }
}
