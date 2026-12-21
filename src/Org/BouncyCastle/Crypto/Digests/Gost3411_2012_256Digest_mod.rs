use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Gost3411_2012_256Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Gost3411_2012_256Digest", feature = "Org+BouncyCastle+Crypto+Digests+Gost3411_2012_256Digest")]
    class Gost3411_2012_256Digest: crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012Digest {
        methods {
            virtual(14) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(15) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(16) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_Gost3411_2012_256Digest1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012_256Digest>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Gost3411_2012_256Digest1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411_2012_256Digest>) = ".ctor";
            virtual(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
