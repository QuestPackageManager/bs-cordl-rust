use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SM3Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SM3Digest", feature = "Org+BouncyCastle+Crypto+Digests+SM3Digest")]
    class SM3Digest: crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest {
        fields {
            pub V: __il::Gc<__il::Il2CppArray<u32>>,
            pub inwords: __il::Gc<__il::Il2CppArray<u32>>,
            pub xOff: i32,
            pub W: __il::Gc<__il::Il2CppArray<u32>>,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
            DIGEST_LENGTH: i32 = 32i32;
        }
        methods {
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SM3Digest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn FF0(x: u32, y: u32, z: u32) -> u32;
            inst fn FF1(x: u32, y: u32, z: u32) -> u32;
            inst fn GG0(x: u32, y: u32, z: u32) -> u32;
            inst fn GG1(x: u32, y: u32, z: u32) -> u32;
            virtual(18) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_SM3Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SM3Digest>);
            inst fn P0(x: u32) -> u32;
            inst fn P1(x: u32) -> u32;
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_1() = "Reset";
            virtual(21) fn Reset_IMemoable0(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SM3Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SM3Digest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
