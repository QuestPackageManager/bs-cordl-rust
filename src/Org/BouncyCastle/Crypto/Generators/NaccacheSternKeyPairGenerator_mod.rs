use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+NaccacheSternKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "NaccacheSternKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+NaccacheSternKeyPairGenerator")]
    class NaccacheSternKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::NaccacheSternKeyGenerationParameters>,
        }
        methods {
            inst fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn findFirstPrimes(count: i32) -> __il::Gc<crate::System::Collections::IList>;
            static fn generatePrime(bitLength: i32, certainty: i32, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn permuteList(arr: __il::Gc<crate::System::Collections::IList>, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
