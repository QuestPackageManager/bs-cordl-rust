use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+NonMemoableDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "NonMemoableDigest", feature = "Org+BouncyCastle+Crypto+Digests+NonMemoableDigest")]
    class NonMemoableDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        fields {
            pub mBaseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(15) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(17) fn GetByteLength() -> i32;
            virtual(12) fn GetDigestSize() -> i32;
            ctor fn New(baseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(16) fn Reset();
            virtual(13) fn Update(input: u8);
            inst fn _ctor(baseDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
