use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoRemoteCertificateValidationCallback")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoRemoteCertificateValidationCallback", feature = "Mono+Security+Interface+MonoRemoteCertificateValidationCallback")]
    class MonoRemoteCertificateValidationCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(targetHost: __il::Gc<__il::Il2CppString>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, sslPolicyErrors: crate::Mono::Security::Interface::MonoSslPolicyErrors) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
