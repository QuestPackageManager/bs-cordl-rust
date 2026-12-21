use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DsaKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DsaKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+DsaKeyPairGenerator")]
    class DsaKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaKeyGenerationParameters>,
        }
        methods {
            static fn CalculatePublicKey(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            static fn GeneratePrivateKey(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
