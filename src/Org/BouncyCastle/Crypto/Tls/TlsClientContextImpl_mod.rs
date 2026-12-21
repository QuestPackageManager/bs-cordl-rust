use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsClientContextImpl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsClientContextImpl", feature = "Org+BouncyCastle+Crypto+Tls+TlsClientContextImpl")]
    class TlsClientContextImpl: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsContext {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsClientContext,
            crate::Org::BouncyCastle::Crypto::Tls::TlsContext,
        }
        methods {
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) = ".ctor";
            virtual(17) fn get_IsServer() -> bool;
        }
    }
}
