use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+UnityTlsProvider")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTlsProvider", feature = "Mono+Unity+UnityTlsProvider")]
    class UnityTlsProvider: crate::Mono::Net::Security::MobileTlsProvider {
        methods {
            virtual(11) fn CreateSslStream(sslStream: __il::Gc<crate::System::Net::Security::SslStream>, innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) -> __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>;
            ctor fn New();
            virtual(12) fn ValidateCertificate(validator: __il::Gc<crate::Mono::Net::Security::ChainValidationHelper>, targetHost: __il::Gc<__il::Il2CppString>, serverMode: bool, certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, wantsChain: bool, chain: __il::ByRefMut<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>>, errors: __il::ByRefMut<crate::System::Net::Security::SslPolicyErrors>, status11: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ID() -> crate::System::Guid;
            virtual(5) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_SupportedProtocols() -> crate::System::Security::Authentication::SslProtocols;
            virtual(10) fn get_SupportsCleanShutdown() -> bool;
            virtual(7) fn get_SupportsConnectionInfo() -> bool;
            virtual(8) fn get_SupportsMonoExtensions() -> bool;
            virtual(6) fn get_SupportsSslStream() -> bool;
            static fn x509verify_callback(userData: __il::Gc<__il::Il2CppObject>, cert: crate::Mono::Unity::UnityTls_unitytls_x509_ref, result: crate::Mono::Unity::UnityTls_unitytls_x509verify_result, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result;
        }
    }
}
