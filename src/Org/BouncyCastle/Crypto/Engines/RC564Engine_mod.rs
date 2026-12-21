use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RC564Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RC564Engine", feature = "Org+BouncyCastle+Crypto+Engines+RC564Engine")]
    class RC564Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub _noRounds: i32,
            pub _S: __il::Gc<__il::Il2CppArray<i64>>,
            pub forEncryption: bool,
        }
        methods {
            inst fn BytesToWord(src: __il::Gc<__il::Il2CppArray<u8>>, srcOff: i32) -> i64;
            inst fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(12) fn GetBlockSize() -> i32;
            virtual(13) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn RotateLeft(x: i64, y: i64) -> i64;
            inst fn RotateRight(x: i64, y: i64) -> i64;
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn WordToBytes(word: i64, dst: __il::Gc<__il::Il2CppArray<u8>>, dstOff: i32);
            inst fn _ctor() = ".ctor";
            virtual(10) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
