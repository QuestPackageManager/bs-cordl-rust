use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsAuthentication")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsAuthentication", feature = "Org+BouncyCastle+Crypto+Tls+TlsAuthentication")]
    interface TlsAuthentication, contract = TlsAuthentication_Methods {
        methods {
            virtual(1) fn GetClientCredentials(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            virtual(0) fn NotifyServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
        }
    }
}
