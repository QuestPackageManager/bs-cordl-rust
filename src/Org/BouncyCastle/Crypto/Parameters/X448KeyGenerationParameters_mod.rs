use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+X448KeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "X448KeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+X448KeyGenerationParameters")]
    class X448KeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        methods {
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
