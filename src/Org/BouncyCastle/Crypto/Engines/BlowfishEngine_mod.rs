use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+BlowfishEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "BlowfishEngine", feature = "Org+BouncyCastle+Crypto+Engines+BlowfishEngine")]
    class BlowfishEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub S0: __il::Gc<__il::Il2CppArray<u32>>,
            pub S1: __il::Gc<__il::Il2CppArray<u32>>,
            pub S2: __il::Gc<__il::Il2CppArray<u32>>,
            pub S3: __il::Gc<__il::Il2CppArray<u32>>,
            pub P: __il::Gc<__il::Il2CppArray<u32>>,
            pub encrypting: bool,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            BLOCK_SIZE: i32 = 8i32;
        }
        methods {
            inst fn DecryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32);
            inst fn EncryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32);
            inst fn F(x: u32) -> u32;
            inst fn GetBlockSize() -> i32;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessTable(xl: u32, xr: u32, table: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn Reset();
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
