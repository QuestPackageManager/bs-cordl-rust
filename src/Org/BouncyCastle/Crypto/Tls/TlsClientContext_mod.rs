use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsClientContext")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsClientContext", feature = "Org+BouncyCastle+Crypto+Tls+TlsClientContext")]
    interface TlsClientContext, contract = TlsClientContext_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsContext,
        }
    }
}
