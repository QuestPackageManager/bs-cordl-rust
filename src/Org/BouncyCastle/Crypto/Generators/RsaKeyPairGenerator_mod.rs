use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+RsaKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "RsaKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+RsaKeyPairGenerator")]
    class RsaKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyGenerationParameters>,
        }
        consts {
            DefaultTests: i32 = 100i32;
        }
        methods {
            virtual(8) fn ChooseRandomPrime(bitlength: i32, e: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            virtual(6) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
