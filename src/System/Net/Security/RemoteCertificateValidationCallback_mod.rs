use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+RemoteCertificateValidationCallback")]
cordl_type! {
    #[il2cpp("System.Net.Security", "RemoteCertificateValidationCallback", feature = "System+Net+Security+RemoteCertificateValidationCallback")]
    class RemoteCertificateValidationCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, sslPolicyErrors: crate::System::Net::Security::SslPolicyErrors) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
