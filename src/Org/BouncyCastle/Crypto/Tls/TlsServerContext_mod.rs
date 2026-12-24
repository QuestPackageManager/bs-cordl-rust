use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsServerContext")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsServerContext", feature = "Org+BouncyCastle+Crypto+Tls+TlsServerContext")]
    interface TlsServerContext, contract = TlsServerContext_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsContext,
        }
    }
}
