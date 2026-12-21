use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+CryptoApiEntropySourceProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "CryptoApiEntropySourceProvider", feature = "Org+BouncyCastle+Crypto+Prng+CryptoApiEntropySourceProvider")]
    class CryptoApiEntropySourceProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IEntropySourceProvider,
        }
        fields {
            pub mRng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
            pub mPredictionResistant: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+CryptoApiEntropySourceProvider+CryptoApiEntropySource")]
            pub CryptoApiEntropySource = crate::Org::BouncyCastle::Crypto::Prng::CryptoApiEntropySourceProvider_CryptoApiEntropySource;
        }
        methods {
            inst fn Get(bitsRequired: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>;
            ctor fn New_0();
            ctor fn New_RandomNumberGenerator__cordl_bool1(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>, isPredictionResistant: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RandomNumberGenerator__cordl_bool1(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>, isPredictionResistant: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+CryptoApiEntropySourceProvider+CryptoApiEntropySource"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "CryptoApiEntropySourceProvider/CryptoApiEntropySource", feature = "Org+BouncyCastle+Crypto+Prng+CryptoApiEntropySourceProvider+CryptoApiEntropySource")]
    class CryptoApiEntropySourceProvider_CryptoApiEntropySource: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IEntropySource,
        }
        fields {
            pub mRng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
            pub mPredictionResistant: bool,
            pub mEntropySize: i32,
        }
        methods {
            ctor fn New(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>, predictionResistant: bool, entropySize: i32);
            inst fn Org_BouncyCastle_Crypto_IEntropySource_GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>> = "Org.BouncyCastle.Crypto.IEntropySource.GetEntropy";
            inst fn Org_BouncyCastle_Crypto_IEntropySource_get_EntropySize() -> i32 = "Org.BouncyCastle.Crypto.IEntropySource.get_EntropySize";
            inst fn Org_BouncyCastle_Crypto_IEntropySource_get_IsPredictionResistant() -> bool = "Org.BouncyCastle.Crypto.IEntropySource.get_IsPredictionResistant";
            inst fn _ctor(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>, predictionResistant: bool, entropySize: i32) = ".ctor";
        }
    }
}
