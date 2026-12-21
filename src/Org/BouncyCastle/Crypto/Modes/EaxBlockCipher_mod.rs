use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+EaxBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "EaxBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+EaxBlockCipher")]
    class EaxBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher,
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::SicBlockCipher>,
            pub forEncryption: bool,
            pub blockSize: i32,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub nonceMac: __il::Gc<__il::Il2CppArray<u8>>,
            pub associatedTextMac: __il::Gc<__il::Il2CppArray<u8>>,
            pub macBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub macSize: i32,
            pub bufBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
            pub cipherInitialized: bool,
            pub initialAssociatedText: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Modes+EaxBlockCipher+Tag")]
            pub Tag = crate::Org::BouncyCastle::Crypto::Modes::EaxBlockCipher_Tag;
        }
        methods {
            inst fn CalculateMac();
            virtual(26) fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(19) fn GetBlockSize() -> i32;
            virtual(27) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(29) fn GetOutputSize(len: i32) -> i32;
            virtual(18) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(28) fn GetUpdateOutputSize(len: i32) -> i32;
            virtual(20) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InitCipher();
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            inst fn Process(b: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(22) fn ProcessAadByte(input: u8);
            virtual(23) fn ProcessAadBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(24) fn ProcessByte(input: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(25) fn ProcessBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(21) fn Reset_0() = "Reset";
            inst fn Reset__cordl_bool1(clearMac: bool) = "Reset";
            inst fn VerifyMac(mac: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> bool;
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+EaxBlockCipher+Tag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "EaxBlockCipher/Tag")]
    enum EaxBlockCipher_Tag: u8 {
        C = 2u8,
        H = 1u8,
        N = 0u8,
    }
}
