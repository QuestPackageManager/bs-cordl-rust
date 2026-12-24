use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SerpentEngineBase")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SerpentEngineBase", feature = "Org+BouncyCastle+Crypto+Engines+SerpentEngineBase")]
    class SerpentEngineBase: __il::Il2CppObject, contract = SerpentEngineBase_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub encrypting: bool,
            pub wKey: __il::Gc<__il::Il2CppArray<i32>>,
            pub X0: i32,
            pub X1: i32,
            pub X2: i32,
            pub X3: i32,
        }
        consts {
            PHI: i32 = -1640531527i32;
            ROUNDS: i32 = 32i32;
        }
        methods {
            abstract(17) fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            abstract(16) fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(13) fn GetBlockSize() -> i32;
            inst fn Ib0(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib1(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib2(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib3(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib4(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib5(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib6(a: i32, b: i32, c: i32, d: i32);
            inst fn Ib7(a: i32, b: i32, c: i32, d: i32);
            virtual(10) fn Init(encrypting: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InverseLT();
            inst fn LT();
            abstract(15) fn MakeWorkingKey(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            ctor fn New();
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(14) fn Reset();
            static fn RotateLeft(x: i32, bits: i32) -> i32;
            static fn RotateRight(x: i32, bits: i32) -> i32;
            inst fn Sb0(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb1(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb2(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb3(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb4(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb5(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb6(a: i32, b: i32, c: i32, d: i32);
            inst fn Sb7(a: i32, b: i32, c: i32, d: i32);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
