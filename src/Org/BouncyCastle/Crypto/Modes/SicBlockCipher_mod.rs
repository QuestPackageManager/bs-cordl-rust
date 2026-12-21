use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+SicBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "SicBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+SicBlockCipher")]
    class SicBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub blockSize: i32,
            pub counter: __il::Gc<__il::Il2CppArray<u8>>,
            pub counterOut: __il::Gc<__il::Il2CppArray<u8>>,
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(14) fn GetBlockSize() -> i32;
            virtual(10) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(11) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(15) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(16) fn Reset();
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
