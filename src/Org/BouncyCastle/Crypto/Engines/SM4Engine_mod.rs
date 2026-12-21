use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SM4Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SM4Engine", feature = "Org+BouncyCastle+Crypto+Engines+SM4Engine")]
    class SM4Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub rk: __il::Gc<__il::Il2CppArray<u32>>,
        }
        consts {
            BlockSize: i32 = 16i32;
        }
        methods {
            inst fn ExpandKey(forEncryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            static fn L(B: u32) -> u32;
            static fn L_ap(B: u32) -> u32;
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            static fn T(Z: u32) -> u32;
            inst fn T_ap(Z: u32) -> u32;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
            static fn tau(A: u32) -> u32;
        }
    }
}
