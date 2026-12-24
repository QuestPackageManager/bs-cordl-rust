use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IAuthenticationModule")]
cordl_type! {
    #[il2cpp("System.Net", "IAuthenticationModule", feature = "System+Net+IAuthenticationModule")]
    interface IAuthenticationModule, contract = IAuthenticationModule_Methods {
        methods {
            virtual(0) fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, request: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            virtual(1) fn PreAuthenticate(request: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            virtual(2) fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
