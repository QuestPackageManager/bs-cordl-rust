use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Gost3411_2012_512Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Gost3411_2012_512Digest", feature = "Org+BouncyCastle+Crypto+Digests+Gost3411_2012_512Digest")]
    class Gost3411_2012_512Digest: crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012Digest {
        methods {
            virtual(14) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(16) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_Gost3411_2012_512Digest1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012_512Digest>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Gost3411_2012_512Digest1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012_512Digest>) = ".ctor";
            virtual(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
