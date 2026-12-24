use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+X509PalImpl")]
cordl_type! {
    #[il2cpp("Mono", "X509PalImpl", feature = "Mono+X509PalImpl")]
    class X509PalImpl: __il::Il2CppObject, contract = X509PalImpl_Methods {
        methods {
            static fn ConvertData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetCertContentType(rawData: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::X509Certificates::X509ContentType;
            inst fn ImportFallback_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "ImportFallback";
            inst fn ImportFallback_SafePasswordHandle_X509KeyStorageFlags1(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "ImportFallback";
            abstract(4) fn Import_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            abstract(5) fn Import_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags1(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            abstract(6) fn Import_X509Certificate2(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl> = "Import";
            ctor fn New();
            static fn PEM(_cordl_type: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            inst fn get_SupportsLegacyBasicConstraintsExtension() -> bool;
        }
    }
}
