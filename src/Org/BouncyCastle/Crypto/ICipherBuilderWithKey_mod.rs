use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+ICipherBuilderWithKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "ICipherBuilderWithKey", feature = "Org+BouncyCastle+Crypto+ICipherBuilderWithKey")]
    interface ICipherBuilderWithKey, contract = ICipherBuilderWithKey_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherBuilder,
        }
        methods {
            virtual(0) fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
