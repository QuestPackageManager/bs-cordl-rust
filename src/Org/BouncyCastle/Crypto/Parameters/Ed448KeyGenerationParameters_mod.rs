use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Ed448KeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Ed448KeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Ed448KeyGenerationParameters")]
    class Ed448KeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        methods {
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
