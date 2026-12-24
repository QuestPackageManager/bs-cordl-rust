use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IEntropySourceProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IEntropySourceProvider", feature = "Org+BouncyCastle+Crypto+IEntropySourceProvider")]
    interface IEntropySourceProvider, contract = IEntropySourceProvider_Methods {
        methods {
            virtual(0) fn Get(bitsRequired: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>;
        }
    }
}
