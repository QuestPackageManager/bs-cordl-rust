use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+SslClientAuthenticationOptions")]
cordl_type! {
    #[il2cpp("System.Net.Security", "SslClientAuthenticationOptions", feature = "System+Net+Security+SslClientAuthenticationOptions")]
    class SslClientAuthenticationOptions: __il::Il2CppObject {
        fields {
            pub _encryptionPolicy: crate::System::Net::Security::EncryptionPolicy,
            pub _checkCertificateRevocation: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode,
            pub _enabledSslProtocols: crate::System::Security::Authentication::SslProtocols,
            pub _allowRenegotiation: bool,
            pub _LocalCertificateSelectionCallback_k__BackingField: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>,
            pub _RemoteCertificateValidationCallback_k__BackingField: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>,
            pub _TargetHost_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ClientCertificates_k__BackingField: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            inst fn get_EnabledSslProtocols() -> crate::System::Security::Authentication::SslProtocols;
            inst fn get_LocalCertificateSelectionCallback() -> __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>;
            inst fn get_RemoteCertificateValidationCallback() -> __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>;
            inst fn get_TargetHost() -> __il::Gc<__il::Il2CppString>;
            inst fn set_CertificateRevocationCheckMode(value: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode);
            inst fn set_ClientCertificates(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            inst fn set_EnabledSslProtocols(value: crate::System::Security::Authentication::SslProtocols);
            inst fn set_EncryptionPolicy(value: crate::System::Net::Security::EncryptionPolicy);
            inst fn set_LocalCertificateSelectionCallback(value: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>);
            inst fn set_TargetHost(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
