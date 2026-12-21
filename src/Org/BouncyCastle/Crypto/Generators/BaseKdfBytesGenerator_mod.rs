use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+BaseKdfBytesGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "BaseKdfBytesGenerator", feature = "Org+BouncyCastle+Crypto+Generators+BaseKdfBytesGenerator")]
    class BaseKdfBytesGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        fields {
            pub counterStart: i32,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub shared: __il::Gc<__il::Il2CppArray<u8>>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(9) fn GenerateBytes(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, length: i32) -> i32;
            virtual(7) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            ctor fn New(counterStart: i32, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor(counterStart: i32, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(8) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
