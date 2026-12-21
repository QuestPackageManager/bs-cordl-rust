use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DHBasicKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DHBasicKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+DHBasicKeyPairGenerator")]
    class DHBasicKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHKeyGenerationParameters>,
        }
        methods {
            virtual(7) fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            virtual(6) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
