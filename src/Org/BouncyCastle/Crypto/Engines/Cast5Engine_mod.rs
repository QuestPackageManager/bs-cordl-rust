use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Cast5Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Cast5Engine", feature = "Org+BouncyCastle+Crypto+Engines+Cast5Engine")]
    class Cast5Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub _Kr: __il::Gc<__il::Il2CppArray<i32>>,
            pub _Km: __il::Gc<__il::Il2CppArray<u32>>,
            pub _encrypting: bool,
            pub _workingKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _rounds: i32,
        }
        consts {
            BLOCK_SIZE: i32 = 8i32;
        }
        methods {
            static fn Bits32ToInts(inData: u32, b: __il::Gc<__il::Il2CppArray<i32>>, offset: i32);
            inst fn CAST_Decipher(L16: u32, R16: u32, result: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn CAST_Encipher(L0: u32, R0: u32, result: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(18) fn DecryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32) -> i32;
            virtual(17) fn EncryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32) -> i32;
            static fn F1(D: u32, Kmi: u32, Kri: i32) -> u32;
            static fn F2(D: u32, Kmi: u32, Kri: i32) -> u32;
            static fn F3(D: u32, Kmi: u32, Kri: i32) -> u32;
            virtual(15) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            static fn IntsTo32bits(b: __il::Gc<__il::Il2CppArray<i32>>, i: i32) -> u32;
            ctor fn New();
            virtual(13) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(14) fn Reset();
            virtual(16) fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
