use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHKeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHKeyGenerationParameters")]
    class DHKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
        }
        methods {
            static fn GetStrength(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> i32;
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
        }
    }
}
