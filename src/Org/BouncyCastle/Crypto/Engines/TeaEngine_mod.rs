use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+TeaEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "TeaEngine", feature = "Org+BouncyCastle+Crypto+Engines+TeaEngine")]
    class TeaEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub _a: u32,
            pub _b: u32,
            pub _c: u32,
            pub _d: u32,
            pub _initialised: bool,
            pub _forEncryption: bool,
        }
        consts {
            block_size: i32 = 8i32;
            d_sum: u32 = 3337565984u32;
            delta: u32 = 2654435769u32;
            rounds: i32 = 32i32;
        }
        methods {
            virtual(12) fn GetBlockSize() -> i32;
            virtual(13) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn decryptBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn encryptBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(10) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_IsPartialBlockOkay() -> bool;
            inst fn setKey(key: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
