use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ServerCertValidationCallback")]
cordl_type! {
    #[il2cpp("System.Net", "ServerCertValidationCallback", feature = "System+Net+ServerCertValidationCallback")]
    class ServerCertValidationCallback: __il::Il2CppObject {
        fields {
            pub m_ValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>,
            pub m_Context: __il::Gc<crate::System::Threading::ExecutionContext>,
        }
        types {
            #[cfg(feature = "System+Net+ServerCertValidationCallback+CallbackContext")]
            pub CallbackContext = crate::System::Net::ServerCertValidationCallback_CallbackContext;
        }
        methods {
            inst fn Callback(state: __il::Gc<__il::Il2CppObject>);
            inst fn Invoke(request: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, sslPolicyErrors: crate::System::Net::Security::SslPolicyErrors) -> bool;
            ctor fn New(validationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>);
            inst fn _ctor(validationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>) = ".ctor";
            inst fn get_ValidationCallback() -> __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ServerCertValidationCallback+CallbackContext")]
cordl_type! {
    #[il2cpp("System.Net", "ServerCertValidationCallback/CallbackContext", feature = "System+Net+ServerCertValidationCallback+CallbackContext")]
    class ServerCertValidationCallback_CallbackContext: __il::Il2CppObject {
        fields {
            pub request: __il::Gc<__il::Il2CppObject>,
            pub certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
            pub chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>,
            pub sslPolicyErrors: crate::System::Net::Security::SslPolicyErrors,
            pub result: bool,
        }
        methods {
            ctor fn New(request: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, sslPolicyErrors: crate::System::Net::Security::SslPolicyErrors);
            inst fn _ctor(request: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, sslPolicyErrors: crate::System::Net::Security::SslPolicyErrors) = ".ctor";
        }
    }
}
