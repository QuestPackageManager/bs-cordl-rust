use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Sha512Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Sha512Digest", feature = "Org+BouncyCastle+Crypto+Digests+Sha512Digest")]
    class Sha512Digest: crate::Org::BouncyCastle::Crypto::Digests::LongDigest {
        consts {
            DigestLength: i32 = 64i32;
        }
        methods {
            virtual(17) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(16) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_Sha512Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha512Digest>);
            virtual(13) fn Reset_0() = "Reset";
            virtual(18) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Sha512Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha512Digest>) = ".ctor";
            virtual(14) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
