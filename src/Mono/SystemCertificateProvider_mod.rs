use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+SystemCertificateProvider")]
cordl_type! {
    #[il2cpp("Mono", "SystemCertificateProvider", feature = "Mono+SystemCertificateProvider")]
    class SystemCertificateProvider: __il::Il2CppObject {
        implements {
            crate::Mono::ISystemCertificateProvider,
        }
        methods {
            static fn EnsureInitialized();
            static fn GetX509Pal() -> __il::Gc<crate::Mono::X509PalImpl>;
            inst fn Import_Il2CppArray_CertificateImportFlags0(data: __il::Gc<__il::Il2CppArray<u8>>, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            inst fn Import_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags_CertificateImportFlags1(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            inst fn Import_X509Certificate_CertificateImportFlags2(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            inst fn Mono_ISystemCertificateProvider_Import_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags_CertificateImportFlags0(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Mono.ISystemCertificateProvider.Import";
            inst fn Mono_ISystemCertificateProvider_Import_X509Certificate_CertificateImportFlags1(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, importFlags: crate::Mono::CertificateImportFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Mono.ISystemCertificateProvider.Import";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_X509Pal() -> __il::Gc<crate::Mono::X509PalImpl>;
        }
    }
}
