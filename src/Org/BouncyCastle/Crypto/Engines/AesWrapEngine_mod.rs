use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+AesWrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "AesWrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+AesWrapEngine")]
    class AesWrapEngine: crate::Org::BouncyCastle::Crypto::Engines::Rfc3394WrapEngine {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
