use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+ChainValidationHelper")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "ChainValidationHelper", feature = "Mono+Net+Security+ChainValidationHelper")]
    class ChainValidationHelper: __il::Il2CppObject {
        implements {
            crate::Mono::Security::Interface::ICertificateValidator,
        }
        fields {
            pub owner: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Net::Security::SslStream>>>,
            pub settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>,
            pub certValidationCallback: __il::Gc<crate::System::Net::ServerCertValidationCallback>,
            pub certSelectionCallback: __il::Gc<crate::System::Net::Security::LocalCertSelectionCallback>,
            pub tlsStream: __il::Gc<crate::Mono::Net::Security::MonoTlsStream>,
            pub request: __il::Gc<crate::System::Net::HttpWebRequest>,
        }
        methods {
            static fn Create(provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::ByRefMut<__il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>>, stream: __il::Gc<crate::Mono::Net::Security::MonoTlsStream>) -> __il::Gc<crate::Mono::Net::Security::ChainValidationHelper>;
            static fn DefaultSelectionCallback(targetHost: __il::Gc<__il::Il2CppString>, localCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            static fn GetInternalValidator(owner: __il::Gc<crate::System::Net::Security::SslStream>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) -> __il::Gc<crate::Mono::Net::Security::ChainValidationHelper>;
            static fn GetValidationCallback(settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) -> __il::Gc<crate::System::Net::ServerCertValidationCallback>;
            inst fn InvokeCallback(leaf: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, errors: crate::System::Net::Security::SslPolicyErrors) -> bool;
            ctor fn New(owner: __il::Gc<crate::System::Net::Security::SslStream>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, cloneSettings: bool, stream: __il::Gc<crate::Mono::Net::Security::MonoTlsStream>);
            inst fn SelectClientCertificate(targetHost: __il::Gc<__il::Il2CppString>, localCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, clientCertificate: __il::ByRefMut<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>>) -> bool;
            inst fn ValidateCertificate(host: __il::Gc<__il::Il2CppString>, serverMode: bool, leaf: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>) -> __il::Gc<crate::Mono::Security::Interface::ValidationResult>;
            inst fn ValidateChain_ByRefMut1(host: __il::Gc<__il::Il2CppString>, server: bool, leaf: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::ByRefMut<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>>, certs: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, errors: crate::System::Net::Security::SslPolicyErrors) -> __il::Gc<crate::Mono::Security::Interface::ValidationResult> = "ValidateChain";
            inst fn ValidateChain_X509Chain0(host: __il::Gc<__il::Il2CppString>, server: bool, leaf: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, certs: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, errors: crate::System::Net::Security::SslPolicyErrors) -> __il::Gc<crate::Mono::Security::Interface::ValidationResult> = "ValidateChain";
            inst fn _ctor(owner: __il::Gc<crate::System::Net::Security::SslStream>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, cloneSettings: bool, stream: __il::Gc<crate::Mono::Net::Security::MonoTlsStream>) = ".ctor";
            inst fn get_Settings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
        }
    }
}
