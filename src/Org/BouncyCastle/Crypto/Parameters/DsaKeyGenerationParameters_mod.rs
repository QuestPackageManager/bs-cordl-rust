use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaKeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaKeyGenerationParameters")]
    class DsaKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>,
        }
        methods {
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>;
        }
    }
}
