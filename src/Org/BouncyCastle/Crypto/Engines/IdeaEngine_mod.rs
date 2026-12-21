use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+IdeaEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "IdeaEngine", feature = "Org+BouncyCastle+Crypto+Engines+IdeaEngine")]
    class IdeaEngine: __il::Il2CppObject {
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
            inst fn AddInv(x: i32) -> i32;
            inst fn BytesToWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            inst fn ExpandKey(uKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GenerateWorkingKey(forEncryption: bool, userKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(13) fn GetBlockSize() -> i32;
            inst fn IdeaFunc(workingKey: __il::Gc<__il::Il2CppArray<i32>>, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InvertKey(inKey: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn Mul(x: i32, y: i32) -> i32;
            inst fn MulInv(x: i32) -> i32;
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn WordToBytes(word: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
