use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+NoekeonEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "NoekeonEngine", feature = "Org+BouncyCastle+Crypto+Engines+NoekeonEngine")]
    class NoekeonEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub k: __il::Gc<__il::Il2CppArray<u32>>,
            pub _initialised: bool,
            pub _forEncryption: bool,
        }
        consts {
            Size: i32 = 16i32;
        }
        methods {
            inst fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(12) fn GetBlockSize() -> i32;
            virtual(13) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            virtual(10) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
