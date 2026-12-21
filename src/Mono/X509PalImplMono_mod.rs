use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+X509PalImplMono")]
cordl_type! {
    #[il2cpp("Mono", "X509PalImplMono", feature = "Mono+X509PalImplMono")]
    class X509PalImplMono: crate::Mono::X509PalImpl {
        methods {
            virtual(4) fn Import_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            virtual(5) fn Import_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags1(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            virtual(6) fn Import_X509Certificate2(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
