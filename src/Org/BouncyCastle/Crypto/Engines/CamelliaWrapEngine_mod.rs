use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+CamelliaWrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "CamelliaWrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+CamelliaWrapEngine")]
    class CamelliaWrapEngine: crate::Org::BouncyCastle::Crypto::Engines::Rfc3394WrapEngine {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
