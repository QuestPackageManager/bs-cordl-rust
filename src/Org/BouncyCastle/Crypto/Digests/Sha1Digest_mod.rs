use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Sha1Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Sha1Digest", feature = "Org+BouncyCastle+Crypto+Digests+Sha1Digest")]
    class Sha1Digest: crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest {
        fields {
            pub H1: u32,
            pub H2: u32,
            pub H3: u32,
            pub H4: u32,
            pub H5: u32,
            pub X: __il::Gc<__il::Il2CppArray<u32>>,
            pub xOff: i32,
        }
        consts {
            DigestLength: i32 = 20i32;
            Y1: u32 = 1518500249u32;
            Y2: u32 = 1859775393u32;
            Y3: u32 = 2400959708u32;
            Y4: u32 = 3395469782u32;
        }
        methods {
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha1Digest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            static fn F(u: u32, v: u32, w: u32) -> u32;
            static fn G(u: u32, v: u32, w: u32) -> u32;
            virtual(18) fn GetDigestSize() -> i32;
            static fn H(u: u32, v: u32, w: u32) -> u32;
            ctor fn New_0();
            ctor fn New_Sha1Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha1Digest>);
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_0() = "Reset";
            virtual(21) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Sha1Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha1Digest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
