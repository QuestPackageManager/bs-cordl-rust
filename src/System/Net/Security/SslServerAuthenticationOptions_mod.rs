use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+SslServerAuthenticationOptions")]
cordl_type! {
    #[il2cpp("System.Net.Security", "SslServerAuthenticationOptions", feature = "System+Net+Security+SslServerAuthenticationOptions")]
    class SslServerAuthenticationOptions: __il::Il2CppObject {
        fields {
            pub _checkCertificateRevocation: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode,
            pub _enabledSslProtocols: crate::System::Security::Authentication::SslProtocols,
            pub _encryptionPolicy: crate::System::Net::Security::EncryptionPolicy,
            pub _allowRenegotiation: bool,
            pub _ClientCertificateRequired_k__BackingField: bool,
            pub _ServerCertificate_k__BackingField: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ClientCertificateRequired() -> bool;
            inst fn get_EnabledSslProtocols() -> crate::System::Security::Authentication::SslProtocols;
            inst fn get_ServerCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            inst fn set_CertificateRevocationCheckMode(value: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode);
            inst fn set_ClientCertificateRequired(value: bool);
            inst fn set_EnabledSslProtocols(value: crate::System::Security::Authentication::SslProtocols);
            inst fn set_EncryptionPolicy(value: crate::System::Net::Security::EncryptionPolicy);
            inst fn set_ServerCertificate(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
        }
    }
}
