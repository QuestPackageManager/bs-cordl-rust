use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsCredentials", feature = "Org+BouncyCastle+Crypto+Tls+TlsCredentials")]
    interface TlsCredentials, contract = TlsCredentials_Methods {
        methods {
            virtual(0) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
        }
    }
}
