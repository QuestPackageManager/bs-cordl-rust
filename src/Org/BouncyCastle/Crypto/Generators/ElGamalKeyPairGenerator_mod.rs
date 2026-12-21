use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+ElGamalKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "ElGamalKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+ElGamalKeyPairGenerator")]
    class ElGamalKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalKeyGenerationParameters>,
        }
        methods {
            inst fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
