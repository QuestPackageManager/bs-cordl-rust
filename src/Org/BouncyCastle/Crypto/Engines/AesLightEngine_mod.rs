use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+AesLightEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "AesLightEngine", feature = "Org+BouncyCastle+Crypto+Engines+AesLightEngine")]
    class AesLightEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub ROUNDS: i32,
            pub WorkingKey: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u32>>>>,
            pub C0: u32,
            pub C1: u32,
            pub C2: u32,
            pub C3: u32,
            pub forEncryption: bool,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
            m1: u32 = 2155905152u32;
            m2: u32 = 2139062143u32;
            m3: u32 = 27u32;
            m4: u32 = 3233857728u32;
            m5: u32 = 1061109567u32;
        }
        methods {
            inst fn DecryptBlock(KW: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u32>>>>);
            inst fn EncryptBlock(KW: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u32>>>>);
            static fn FFmulX(x: u32) -> u32;
            static fn FFmulX2(x: u32) -> u32;
            inst fn GenerateWorkingKey(key: __il::Gc<__il::Il2CppArray<u8>>, forEncryption: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u32>>>>;
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            static fn Inv_Mcol(x: u32) -> u32;
            static fn Mcol(x: u32) -> u32;
            ctor fn New();
            inst fn PackBlock(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            static fn Shift(r: u32, shift: i32) -> u32;
            static fn SubWord(x: u32) -> u32;
            inst fn UnPackBlock(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
