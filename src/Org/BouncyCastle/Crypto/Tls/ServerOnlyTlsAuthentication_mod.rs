use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ServerOnlyTlsAuthentication")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ServerOnlyTlsAuthentication", feature = "Org+BouncyCastle+Crypto+Tls+ServerOnlyTlsAuthentication")]
    class ServerOnlyTlsAuthentication: __il::Il2CppObject, contract = ServerOnlyTlsAuthentication_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication,
        }
        methods {
            inst fn GetClientCredentials(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            ctor fn New();
            abstract(6) fn NotifyServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            inst fn _ctor() = ".ctor";
        }
    }
}
