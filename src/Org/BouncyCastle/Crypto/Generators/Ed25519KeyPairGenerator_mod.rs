use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Ed25519KeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Ed25519KeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Ed25519KeyPairGenerator")]
    class Ed25519KeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(7) fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            virtual(6) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
