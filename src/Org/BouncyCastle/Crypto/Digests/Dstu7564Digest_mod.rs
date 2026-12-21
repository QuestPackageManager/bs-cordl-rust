use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Dstu7564Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Dstu7564Digest", feature = "Org+BouncyCastle+Crypto+Digests+Dstu7564Digest")]
    class Dstu7564Digest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub hashSize: i32,
            pub blockSize: i32,
            pub columns: i32,
            pub rounds: i32,
            pub state: __il::Gc<__il::Il2CppArray<u64>>,
            pub tempState1: __il::Gc<__il::Il2CppArray<u64>>,
            pub tempState2: __il::Gc<__il::Il2CppArray<u64>>,
            pub inputBlocks: u64,
            pub bufOff: i32,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            NB_1024: i32 = 16i32;
            NB_512: i32 = 8i32;
            NR_1024: i32 = 14i32;
            NR_512: i32 = 10i32;
        }
        methods {
            virtual(17) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(21) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Dstu7564Digest>);
            virtual(18) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn GetByteLength() -> i32;
            virtual(14) fn GetDigestSize() -> i32;
            static fn MixColumn(c: u64) -> u64;
            inst fn MixColumns(s: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New_Dstu7564Digest0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Dstu7564Digest>);
            ctor fn New_i32_1(hashSizeBits: i32);
            inst fn P(s: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(20) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            inst fn Q(s: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(19) fn Reset_0() = "Reset";
            virtual(22) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            static fn Rotate(n: i32, x: u64) -> u64;
            inst fn ShiftRows(s: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn SubBytes(s: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(16) fn Update(input: u8);
            inst fn _ctor_Dstu7564Digest0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Dstu7564Digest>) = ".ctor";
            inst fn _ctor_i32_1(hashSizeBits: i32) = ".ctor";
            virtual(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
