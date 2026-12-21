use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Gost28147Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Gost28147Engine", feature = "Org+BouncyCastle+Crypto+Engines+Gost28147Engine")]
    class Gost28147Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub workingKey: __il::Gc<__il::Il2CppArray<i32>>,
            pub forEncryption: bool,
            pub S: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            BlockSize: i32 = 8i32;
        }
        methods {
            static fn AddSBox(sBoxName: __il::Gc<__il::Il2CppString>, sBox: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(13) fn GetBlockSize() -> i32;
            static fn GetSBox(sBoxName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetSBoxName(sBox: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            inst fn Gost28147Func(workingKey: __il::Gc<__il::Il2CppArray<i32>>, inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn Gost28147_mainStep(n1: i32, key: i32) -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            static fn bytesToint(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            inst fn generateWorkingKey(forEncryption: bool, userKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
            static fn intTobytes(num: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
        }
    }
}
