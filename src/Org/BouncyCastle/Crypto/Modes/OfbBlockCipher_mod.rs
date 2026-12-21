use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+OfbBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "OfbBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+OfbBlockCipher")]
    class OfbBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
            pub ofbV: __il::Gc<__il::Il2CppArray<u8>>,
            pub ofbOutV: __il::Gc<__il::Il2CppArray<u8>>,
            pub blockSize: i32,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
        }
        methods {
            inst fn GetBlockSize() -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, blockSize: i32);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Reset();
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, blockSize: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
