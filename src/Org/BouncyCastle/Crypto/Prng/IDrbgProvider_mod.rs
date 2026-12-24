use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+IDrbgProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "IDrbgProvider", feature = "Org+BouncyCastle+Crypto+Prng+IDrbgProvider")]
    interface IDrbgProvider, contract = IDrbgProvider_Methods {
        methods {
            virtual(0) fn Get(entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg>;
        }
    }
}
