use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateImpl")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509CertificateImpl", feature = "System+Security+Cryptography+X509Certificates+X509CertificateImpl")]
    class X509CertificateImpl: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(6) fn Clone() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            virtual(20) fn CopyWithPrivateKey(privateKey: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            inst fn Dispose_0() = "Dispose";
            virtual(21) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(1) fn Finalize();
            virtual(19) fn GetDSAPrivateKey() -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            inst fn GetHashCode() -> i32;
            virtual(18) fn GetRSAPrivateKey() -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            ctor fn New();
            inst fn ThrowIfContextInvalid();
            inst fn _ctor() = ".ctor";
            virtual(17) fn get_HasPrivateKey() -> bool;
            virtual(5) fn get_IsValid() -> bool;
            virtual(7) fn get_Issuer() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_KeyAlgorithm() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_KeyAlgorithmParameters() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn get_NotAfter() -> crate::System::DateTime;
            virtual(11) fn get_NotBefore() -> crate::System::DateTime;
            virtual(15) fn get_PublicKeyValue() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(16) fn get_SerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn get_Subject() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_Thumbprint() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
