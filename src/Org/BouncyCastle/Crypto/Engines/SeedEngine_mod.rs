use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SeedEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SeedEngine", feature = "Org+BouncyCastle+Crypto+Engines+SeedEngine")]
    class SeedEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub wKey: __il::Gc<__il::Il2CppArray<i32>>,
            pub forEncryption: bool,
        }
        consts {
            BlockSize: i32 = 16i32;
        }
        methods {
            inst fn F(ki0: i32, ki1: i32, r: i64) -> i64;
            inst fn G(x: i32) -> i32;
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBuf: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn bytesToLong(src: __il::Gc<__il::Il2CppArray<u8>>, srcOff: i32) -> i64;
            inst fn createWorkingKey(inKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn extractW0(lVal: i64) -> i32;
            inst fn extractW1(lVal: i64) -> i32;
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
            inst fn longToBytes(dest: __il::Gc<__il::Il2CppArray<u8>>, destOff: i32, value: i64);
            inst fn phaseCalc1(r0: i32, ki0: i32, r1: i32, ki1: i32) -> i32;
            inst fn phaseCalc2(r0: i32, ki0: i32, r1: i32, ki1: i32) -> i32;
            inst fn rotateLeft8(x: i64) -> i64;
            inst fn rotateRight8(x: i64) -> i64;
        }
    }
}
