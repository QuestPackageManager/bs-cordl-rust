use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MonoSslAuthenticationOptions")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MonoSslAuthenticationOptions", feature = "Mono+Net+Security+MonoSslAuthenticationOptions")]
    class MonoSslAuthenticationOptions: __il::Il2CppObject, contract = MonoSslAuthenticationOptions_Methods {
        fields {
            pub _ServerCertSelectionDelegate_k__BackingField: __il::Gc<crate::System::Net::Security::ServerCertSelectionCallback>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(15) fn get_ClientCertificateRequired() -> bool;
            abstract(13) fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            abstract(5) fn get_EnabledSslProtocols() -> crate::System::Security::Authentication::SslProtocols;
            inst fn get_ServerCertSelectionDelegate() -> __il::Gc<crate::System::Net::Security::ServerCertSelectionCallback>;
            abstract(11) fn get_ServerCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            abstract(4) fn get_ServerMode() -> bool;
            abstract(9) fn get_TargetHost() -> __il::Gc<__il::Il2CppString>;
            abstract(8) fn set_CertificateRevocationCheckMode(value: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode);
            abstract(16) fn set_ClientCertificateRequired(value: bool);
            abstract(14) fn set_ClientCertificates(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            abstract(6) fn set_EnabledSslProtocols(value: crate::System::Security::Authentication::SslProtocols);
            abstract(7) fn set_EncryptionPolicy(value: crate::System::Net::Security::EncryptionPolicy);
            abstract(12) fn set_ServerCertificate(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            abstract(10) fn set_TargetHost(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
