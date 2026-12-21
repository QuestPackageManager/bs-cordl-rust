use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Sha224Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Sha224Digest", feature = "Org+BouncyCastle+Crypto+Digests+Sha224Digest")]
    class Sha224Digest: crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest {
        fields {
            pub H1: u32,
            pub H2: u32,
            pub H3: u32,
            pub H4: u32,
            pub H5: u32,
            pub H6: u32,
            pub H7: u32,
            pub H8: u32,
            pub X: __il::Gc<__il::Il2CppArray<u32>>,
            pub xOff: i32,
        }
        consts {
            DigestLength: i32 = 28i32;
        }
        methods {
            static fn Ch(x: u32, y: u32, z: u32) -> u32;
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha224Digest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(18) fn GetDigestSize() -> i32;
            static fn Maj(x: u32, y: u32, z: u32) -> u32;
            ctor fn New_0();
            ctor fn New_Sha224Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha224Digest>);
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_0() = "Reset";
            virtual(21) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            static fn Sum0(x: u32) -> u32;
            static fn Sum1(x: u32) -> u32;
            static fn Theta0(x: u32) -> u32;
            static fn Theta1(x: u32) -> u32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Sha224Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha224Digest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
