use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICertificateValidator")]
cordl_type! {
    #[il2cpp("", "ICertificateValidator", feature = "ICertificateValidator")]
    interface ICertificateValidator, contract = ICertificateValidator_Methods {
        methods {
            virtual(0) fn ValidateCertificateChain(endPoint: __il::Gc<crate::GlobalNamespace::DnsEndPoint>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, certificateChain: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>);
        }
    }
}
