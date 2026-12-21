use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Kdf+DHKekGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Kdf", "DHKekGenerator", feature = "Org+BouncyCastle+Crypto+Agreement+Kdf+DHKekGenerator")]
    class DHKekGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keySize: i32,
            pub z: __il::Gc<__il::Il2CppArray<u8>>,
            pub partyAInfo: __il::Gc<__il::Il2CppArray<u8>>,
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
