use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+RSACertificateExtensions"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "RSACertificateExtensions", feature = "System+Security+Cryptography+X509Certificates+RSACertificateExtensions")]
    class RSACertificateExtensions: __il::Il2CppObject {
        methods {
            static fn GetRSAPublicKey(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<crate::System::Security::Cryptography::RSA>;
        }
    }
}
