use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+SipHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "SipHash", feature = "Org+BouncyCastle+Crypto+Macs+SipHash")]
    class SipHash: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub c: i32,
            pub d: i32,
            pub k0: i64,
            pub k1: i64,
            pub v0: i64,
            pub v1: i64,
            pub v2: i64,
            pub v3: i64,
            pub m: i64,
            pub wordPos: i32,
            pub wordCount: i32,
        }
        methods {
            virtual(20) fn ApplySipRounds(n: i32);
            virtual(15) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            virtual(16) fn DoFinal_0() -> i64 = "DoFinal";
            virtual(17) fn DoFinal_Il2CppArray_i32_1(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(12) fn GetMacSize() -> i32;
            virtual(13) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_i32_i32_1(c: i32, d: i32);
            virtual(19) fn ProcessMessageWord();
            virtual(18) fn Reset();
            static fn RotateLeft(x: i64, n: i32) -> i64;
            virtual(14) fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_1(c: i32, d: i32) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
