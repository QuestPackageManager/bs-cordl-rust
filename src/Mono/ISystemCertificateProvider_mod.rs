use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+ISystemCertificateProvider")]
cordl_type! {
    #[il2cpp("Mono", "ISystemCertificateProvider", feature = "Mono+ISystemCertificateProvider")]
    interface ISystemCertificateProvider, contract = ISystemCertificateProvider_Methods {
        methods {
            virtual(0) fn Import_Il2CppArray_CertificateImportFlags0(data: __il::Gc<__il::Il2CppArray<u8>>, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            virtual(1) fn Import_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags_CertificateImportFlags1(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            virtual(2) fn Import_X509Certificate_CertificateImportFlags2(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
        }
    }
}
