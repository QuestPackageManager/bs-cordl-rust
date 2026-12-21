use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+BasicEntropySourceProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "BasicEntropySourceProvider", feature = "Org+BouncyCastle+Crypto+Prng+BasicEntropySourceProvider")]
    class BasicEntropySourceProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IEntropySourceProvider,
        }
        fields {
            pub mSecureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mPredictionResistant: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+BasicEntropySourceProvider+BasicEntropySource")]
            pub BasicEntropySource = crate::Org::BouncyCastle::Crypto::Prng::BasicEntropySourceProvider_BasicEntropySource;
        }
        methods {
            inst fn Get(bitsRequired: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>;
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, isPredictionResistant: bool);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, isPredictionResistant: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+BasicEntropySourceProvider+BasicEntropySource"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "BasicEntropySourceProvider/BasicEntropySource", feature = "Org+BouncyCastle+Crypto+Prng+BasicEntropySourceProvider+BasicEntropySource")]
    class BasicEntropySourceProvider_BasicEntropySource: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IEntropySource,
        }
        fields {
            pub mSecureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mPredictionResistant: bool,
            pub mEntropySize: i32,
        }
        methods {
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool, entropySize: i32);
            inst fn Org_BouncyCastle_Crypto_IEntropySource_GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>> = "Org.BouncyCastle.Crypto.IEntropySource.GetEntropy";
            inst fn Org_BouncyCastle_Crypto_IEntropySource_get_EntropySize() -> i32 = "Org.BouncyCastle.Crypto.IEntropySource.get_EntropySize";
            inst fn Org_BouncyCastle_Crypto_IEntropySource_get_IsPredictionResistant() -> bool = "Org.BouncyCastle.Crypto.IEntropySource.get_IsPredictionResistant";
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool, entropySize: i32) = ".ctor";
        }
    }
}
