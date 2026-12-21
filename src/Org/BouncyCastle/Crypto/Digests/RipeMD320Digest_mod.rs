use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+RipeMD320Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "RipeMD320Digest", feature = "Org+BouncyCastle+Crypto+Digests+RipeMD320Digest")]
    class RipeMD320Digest: crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest {
        fields {
            pub H0: i32,
            pub H1: i32,
            pub H2: i32,
            pub H3: i32,
            pub H4: i32,
            pub H5: i32,
            pub H6: i32,
            pub H7: i32,
            pub H8: i32,
            pub H9: i32,
            pub X: __il::Gc<__il::Il2CppArray<i32>>,
            pub xOff: i32,
        }
        consts {
            DigestLength: i32 = 40i32;
        }
        methods {
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::RipeMD320Digest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn F1(x: i32, y: i32, z: i32) -> i32;
            inst fn F2(x: i32, y: i32, z: i32) -> i32;
            inst fn F3(x: i32, y: i32, z: i32) -> i32;
            inst fn F4(x: i32, y: i32, z: i32) -> i32;
            inst fn F5(x: i32, y: i32, z: i32) -> i32;
            virtual(18) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_RipeMD320Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::RipeMD320Digest>);
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            inst fn RL(x: i32, n: i32) -> i32;
            virtual(13) fn Reset_0() = "Reset";
            virtual(21) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn UnpackWord(word: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RipeMD320Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::RipeMD320Digest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
