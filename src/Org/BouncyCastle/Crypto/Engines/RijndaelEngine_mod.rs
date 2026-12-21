use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RijndaelEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RijndaelEngine", feature = "Org+BouncyCastle+Crypto+Engines+RijndaelEngine")]
    class RijndaelEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub BC: i32,
            pub BC_MASK: i64,
            pub ROUNDS: i32,
            pub blockBits: i32,
            pub workingKey: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i64>>>>,
            pub A0: i64,
            pub A1: i64,
            pub A2: i64,
            pub A3: i64,
            pub forEncryption: bool,
            pub shifts0SC: __il::Gc<__il::Il2CppArray<u8>>,
            pub shifts1SC: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn ApplyS(r: i64, _cordl_box: __il::Gc<__il::Il2CppArray<u8>>) -> i64;
            inst fn DecryptBlock(rk: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i64>>>>);
            inst fn EncryptBlock(rk: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i64>>>>);
            inst fn GenerateWorkingKey(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i64>>>>;
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InvMixColumn();
            inst fn KeyAddition(rk: __il::Gc<__il::Il2CppArray<i64>>);
            inst fn MixColumn();
            inst fn Mul0x2(b: i32) -> u8;
            inst fn Mul0x3(b: i32) -> u8;
            inst fn Mul0x9(b: i32) -> u8;
            inst fn Mul0xb(b: i32) -> u8;
            inst fn Mul0xd(b: i32) -> u8;
            inst fn Mul0xe(b: i32) -> u8;
            ctor fn New_0();
            ctor fn New_i32_1(blockBits: i32);
            inst fn PackBlock(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn Shift(r: i64, shift: i32) -> i64;
            inst fn ShiftRow(shiftsSC: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Substitution(_cordl_box: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn UnPackBlock(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(blockBits: i32) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
