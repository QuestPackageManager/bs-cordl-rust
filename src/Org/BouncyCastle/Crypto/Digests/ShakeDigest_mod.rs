use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+ShakeDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "ShakeDigest", feature = "Org+BouncyCastle+Crypto+Digests+ShakeDigest")]
    class ShakeDigest: crate::Org::BouncyCastle::Crypto::Digests::KeccakDigest {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Crypto::IXof,
        }
        methods {
            static fn CheckBitLength(bitLength: i32) -> i32;
            virtual(21) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(17) fn DoFinal_Il2CppArray_i32_0(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(25) fn DoFinal_i32_1(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outLen: i32) -> i32 = "DoFinal";
            virtual(27) fn DoFinal_i32_u8_i32_3(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outLen: i32, partialByte: u8, partialBits: i32) -> i32 = "DoFinal";
            virtual(18) fn DoFinal_u8_i32_2(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, partialByte: u8, partialBits: i32) -> i32 = "DoFinal";
            virtual(26) fn DoOutput(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outLen: i32) -> i32;
            ctor fn New_0();
            ctor fn New_ShakeDigest2(source: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::ShakeDigest>);
            ctor fn New_i32_1(bitLength: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ShakeDigest2(source: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::ShakeDigest>) = ".ctor";
            inst fn _ctor_i32_1(bitLength: i32) = ".ctor";
            virtual(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
