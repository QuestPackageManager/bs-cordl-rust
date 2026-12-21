use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+NullEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "NullEngine", feature = "Org+BouncyCastle+Crypto+Engines+NullEngine")]
    class NullEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub initialised: bool,
        }
        consts {
            BlockSize: i32 = 1i32;
        }
        methods {
            virtual(13) fn GetBlockSize() -> i32;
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
