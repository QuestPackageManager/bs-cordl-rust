use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MobileTlsProvider")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MobileTlsProvider", feature = "Mono+Net+Security+MobileTlsProvider")]
    class MobileTlsProvider: crate::Mono::Security::Interface::MonoTlsProvider, contract = MobileTlsProvider_Methods {
        methods {
            abstract(11) fn CreateSslStream(sslStream: __il::Gc<crate::System::Net::Security::SslStream>, innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) -> __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>;
            ctor fn New();
            abstract(12) fn ValidateCertificate(validator: __il::Gc<crate::Mono::Net::Security::ChainValidationHelper>, targetHost: __il::Gc<__il::Il2CppString>, serverMode: bool, certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, wantsChain: bool, chain: __il::ByRefMut<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>>, errors: __il::ByRefMut<crate::System::Net::Security::SslPolicyErrors>, status11: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
