use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+UnityTlsConversions")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTlsConversions", feature = "Mono+Unity+UnityTlsConversions")]
    class UnityTlsConversions: __il::Il2CppObject {
        methods {
            static fn ConvertProtocolVersion(protocol: crate::Mono::Unity::UnityTls_unitytls_protocol) -> crate::Mono::Security::Interface::TlsProtocols;
            static fn GetMaxProtocol(protocols: crate::System::Security::Authentication::SslProtocols) -> crate::Mono::Unity::UnityTls_unitytls_protocol;
            static fn GetMinProtocol(protocols: crate::System::Security::Authentication::SslProtocols) -> crate::Mono::Unity::UnityTls_unitytls_protocol;
            static fn VerifyResultToAlertDescription(verifyResult: crate::Mono::Unity::UnityTls_unitytls_x509verify_result, defaultAlert: crate::Mono::Security::Interface::AlertDescription) -> crate::Mono::Security::Interface::AlertDescription;
            static fn VerifyResultToChainStatus(verifyResult: crate::Mono::Unity::UnityTls_unitytls_x509verify_result) -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags;
            static fn VerifyResultToPolicyErrror(verifyResult: crate::Mono::Unity::UnityTls_unitytls_x509verify_result) -> crate::System::Net::Security::SslPolicyErrors;
        }
    }
}
