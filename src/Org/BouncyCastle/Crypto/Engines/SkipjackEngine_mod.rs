use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SkipjackEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SkipjackEngine", feature = "Org+BouncyCastle+Crypto+Engines+SkipjackEngine")]
    class SkipjackEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub key0: __il::Gc<__il::Il2CppArray<i32>>,
            pub key1: __il::Gc<__il::Il2CppArray<i32>>,
            pub key2: __il::Gc<__il::Il2CppArray<i32>>,
            pub key3: __il::Gc<__il::Il2CppArray<i32>>,
            pub encrypting: bool,
        }
        consts {
            BLOCK_SIZE: i32 = 8i32;
        }
        methods {
            virtual(17) fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(16) fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn G(k: i32, w: i32) -> i32;
            virtual(13) fn GetBlockSize() -> i32;
            inst fn H(k: i32, w: i32) -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
