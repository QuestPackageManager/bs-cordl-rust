use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+ShortenedDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "ShortenedDigest", feature = "Org+BouncyCastle+Crypto+Digests+ShortenedDigest")]
    class ShortenedDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        fields {
            pub baseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub length: i32,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            ctor fn New(baseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, length: i32);
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn _ctor(baseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, length: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
