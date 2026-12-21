use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+KeccakDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "KeccakDigest", feature = "Org+BouncyCastle+Crypto+Digests+KeccakDigest")]
    class KeccakDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub state: __il::Gc<__il::Il2CppArray<u64>>,
            pub dataQueue: __il::Gc<__il::Il2CppArray<u8>>,
            pub rate: i32,
            pub bitsInQueue: i32,
            pub fixedOutputLength: i32,
            pub squeezing: bool,
        }
        methods {
            inst fn AbsorbBits(data: i32, bits: i32);
            inst fn Absorb_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "Absorb";
            inst fn Absorb_u8_0(data: u8) = "Absorb";
            virtual(16) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(21) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(source: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::KeccakDigest>);
            virtual(17) fn DoFinal_Il2CppArray_i32_0(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(18) fn DoFinal_u8_i32_1(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, partialByte: u8, partialBits: i32) -> i32 = "DoFinal";
            virtual(20) fn GetByteLength() -> i32;
            virtual(14) fn GetDigestSize() -> i32;
            inst fn Init(bitLength: i32);
            inst fn InitSponge(rate: i32);
            inst fn KeccakAbsorb(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn KeccakExtract();
            inst fn KeccakPermutation();
            ctor fn New_0();
            ctor fn New_KeccakDigest2(source: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::KeccakDigest>);
            ctor fn New_i32_1(bitLength: i32);
            inst fn PadAndSwitchToSqueezingPhase();
            virtual(19) fn Reset_0() = "Reset";
            virtual(22) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Squeeze(output: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, outputLength: i64);
            virtual(15) fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_KeccakDigest2(source: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::KeccakDigest>) = ".ctor";
            inst fn _ctor_i32_1(bitLength: i32) = ".ctor";
            virtual(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
