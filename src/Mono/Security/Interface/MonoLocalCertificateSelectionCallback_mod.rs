use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoLocalCertificateSelectionCallback")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoLocalCertificateSelectionCallback", feature = "Mono+Security+Interface+MonoLocalCertificateSelectionCallback")]
    class MonoLocalCertificateSelectionCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(targetHost: __il::Gc<__il::Il2CppString>, localCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
