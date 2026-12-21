use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2ImplMono"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2ImplMono", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2ImplMono")]
    class X509Certificate2ImplMono: crate::System::Security::Cryptography::X509Certificates::X509Certificate2ImplUnix {
        fields {
            pub intermediateCerts: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>,
            pub _cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>,
        }
        methods {
            virtual(6) fn Clone() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            virtual(19) fn GetDSAPrivateKey() -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            virtual(18) fn GetRSAPrivateKey() -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            virtual(33) fn GetRawCertData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ImportPkcs12_Il2CppString1(rawData: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate> = "ImportPkcs12";
            inst fn ImportPkcs12_SafePasswordHandle0(rawData: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate> = "ImportPkcs12";
            ctor fn New_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags2(rawData: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags);
            ctor fn New_X509Certificate0(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>);
            ctor fn New_X509Certificate2ImplMono1(other: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2ImplMono>);
            virtual(31) fn Verify(thisCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn _ctor_Il2CppArray_SafePasswordHandle_X509KeyStorageFlags2(rawData: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafePasswordHandle>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) = ".ctor";
            inst fn _ctor_X509Certificate0(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>) = ".ctor";
            inst fn _ctor_X509Certificate2ImplMono1(other: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2ImplMono>) = ".ctor";
            inst fn get_Cert() -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            virtual(17) fn get_HasPrivateKey() -> bool;
            virtual(29) fn get_IntermediateCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>;
            virtual(5) fn get_IsValid() -> bool;
            inst fn get_MonoCertificate() -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            virtual(24) fn get_PrivateKey() -> __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>;
            virtual(25) fn set_PrivateKey(value: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
        }
    }
}
