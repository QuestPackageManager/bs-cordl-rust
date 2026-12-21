use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+DesEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "DesEngine", feature = "Org+BouncyCastle+Crypto+Engines+DesEngine")]
    class DesEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub workingKey: __il::Gc<__il::Il2CppArray<i32>>,
        }
        consts {
            BLOCK_SIZE: i32 = 8i32;
        }
        methods {
            static fn DesFunc(wKey: __il::Gc<__il::Il2CppArray<i32>>, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            static fn GenerateWorkingKey(encrypting: bool, key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(14) fn GetBlockSize() -> i32;
            virtual(10) fn GetWorkingKey() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(11) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(15) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(16) fn Reset();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
