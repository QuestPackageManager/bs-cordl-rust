use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Cast6Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Cast6Engine", feature = "Org+BouncyCastle+Crypto+Engines+Cast6Engine")]
    class Cast6Engine: crate::Org::BouncyCastle::Crypto::Engines::Cast5Engine {
        fields {
            pub _Kr: __il::Gc<__il::Il2CppArray<i32>>,
            pub _Km: __il::Gc<__il::Il2CppArray<u32>>,
            pub _Tr: __il::Gc<__il::Il2CppArray<i32>>,
            pub _Tm: __il::Gc<__il::Il2CppArray<u32>>,
            pub _workingKey: __il::Gc<__il::Il2CppArray<u32>>,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
            ROUNDS: i32 = 12i32;
        }
        methods {
            inst fn CAST_Decipher(A: u32, B: u32, C: u32, D: u32, result: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn CAST_Encipher(A: u32, B: u32, C: u32, D: u32, result: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(18) fn DecryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32) -> i32;
            virtual(17) fn EncryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32) -> i32;
            virtual(15) fn GetBlockSize() -> i32;
            ctor fn New();
            virtual(14) fn Reset();
            virtual(16) fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
