use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MonoSslServerAuthenticationOptions")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MonoSslServerAuthenticationOptions", feature = "Mono+Net+Security+MonoSslServerAuthenticationOptions")]
    class MonoSslServerAuthenticationOptions: crate::Mono::Net::Security::MonoSslAuthenticationOptions {
        fields {
            pub _Options_k__BackingField: __il::Gc<crate::System::Net::Security::SslServerAuthenticationOptions>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(15) fn get_ClientCertificateRequired() -> bool;
            virtual(13) fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            virtual(5) fn get_EnabledSslProtocols() -> crate::System::Security::Authentication::SslProtocols;
            inst fn get_Options() -> __il::Gc<crate::System::Net::Security::SslServerAuthenticationOptions>;
            virtual(11) fn get_ServerCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            virtual(4) fn get_ServerMode() -> bool;
            virtual(9) fn get_TargetHost() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn set_CertificateRevocationCheckMode(value: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode);
            virtual(16) fn set_ClientCertificateRequired(value: bool);
            virtual(14) fn set_ClientCertificates(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            virtual(6) fn set_EnabledSslProtocols(value: crate::System::Security::Authentication::SslProtocols);
            virtual(7) fn set_EncryptionPolicy(value: crate::System::Net::Security::EncryptionPolicy);
            virtual(12) fn set_ServerCertificate(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            virtual(10) fn set_TargetHost(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
