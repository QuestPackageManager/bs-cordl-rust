use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ElGamalKeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ElGamalKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ElGamalKeyGenerationParameters")]
    class ElGamalKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>,
        }
        methods {
            static fn GetStrength(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) -> i32;
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>;
        }
    }
}
