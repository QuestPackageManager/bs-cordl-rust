use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+LocalCertSelectionCallback")]
cordl_type! {
    #[il2cpp("System.Net.Security", "LocalCertSelectionCallback", feature = "System+Net+Security+LocalCertSelectionCallback")]
    class LocalCertSelectionCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(targetHost: __il::Gc<__il::Il2CppString>, localCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
