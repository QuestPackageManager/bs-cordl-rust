use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Kdf+ConcatenationKdfGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Kdf", "ConcatenationKdfGenerator", feature = "Org+BouncyCastle+Crypto+Agreement+Kdf+ConcatenationKdfGenerator")]
    class ConcatenationKdfGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mShared: __il::Gc<__il::Il2CppArray<u8>>,
            pub mOtherInfo: __il::Gc<__il::Il2CppArray<u8>>,
            pub mHLen: i32,
        }
        methods {
            virtual(9) fn GenerateBytes(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, len: i32) -> i32;
            virtual(7) fn Init(param: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(8) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
