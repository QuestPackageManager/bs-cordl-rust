use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Helper")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Helper", feature = "System+Security+Cryptography+X509Certificates+X509Helper")]
    class X509Helper: __il::Il2CppObject {
        methods {
            static fn GetInvalidContextException() -> __il::Gc<crate::System::Exception>;
            static fn Import_Il2CppArray0(rawData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            static fn Import_SafePasswordHandle_X509KeyStorageFlags1(rawData: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "Import";
            static fn InitFromCertificate_X509Certificate0(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "InitFromCertificate";
            static fn InitFromCertificate_X509CertificateImpl1(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl> = "InitFromCertificate";
            static fn IsValid(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>) -> bool;
            static fn ThrowIfContextInvalid(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>);
            static fn get_CertificateProvider() -> __il::Gc<crate::Mono::ISystemCertificateProvider>;
        }
    }
}
