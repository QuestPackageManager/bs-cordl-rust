use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsServerContextImpl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsServerContextImpl", feature = "Org+BouncyCastle+Crypto+Tls+TlsServerContextImpl")]
    class TlsServerContextImpl: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsContext {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsContext,
            crate::Org::BouncyCastle::Crypto::Tls::TlsServerContext,
        }
        methods {
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) = ".ctor";
            virtual(17) fn get_IsServer() -> bool;
        }
    }
}
