use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+MD4Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "MD4Digest", feature = "Org+BouncyCastle+Crypto+Digests+MD4Digest")]
    class MD4Digest: crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest {
        fields {
            pub H1: i32,
            pub H2: i32,
            pub H3: i32,
            pub H4: i32,
            pub X: __il::Gc<__il::Il2CppArray<i32>>,
            pub xOff: i32,
        }
        consts {
            DigestLength: i32 = 16i32;
            S11: i32 = 3i32;
            S12: i32 = 7i32;
            S13: i32 = 11i32;
            S14: i32 = 19i32;
            S21: i32 = 3i32;
            S22: i32 = 5i32;
            S23: i32 = 9i32;
            S24: i32 = 13i32;
            S31: i32 = 3i32;
            S32: i32 = 9i32;
            S33: i32 = 11i32;
            S34: i32 = 15i32;
        }
        methods {
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD4Digest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn F(u: i32, v: i32, w: i32) -> i32;
            inst fn G(u: i32, v: i32, w: i32) -> i32;
            virtual(18) fn GetDigestSize() -> i32;
            inst fn H(u: i32, v: i32, w: i32) -> i32;
            ctor fn New_0();
            ctor fn New_MD4Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD4Digest>);
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_0() = "Reset";
            virtual(21) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn RotateLeft(x: i32, n: i32) -> i32;
            inst fn UnpackWord(word: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_MD4Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD4Digest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
