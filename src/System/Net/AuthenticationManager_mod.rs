use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+AuthenticationManager")]
cordl_type! {
    #[il2cpp("System.Net", "AuthenticationManager", feature = "System+Net+AuthenticationManager")]
    class AuthenticationManager: __il::Il2CppObject {
        methods {
            static fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, request: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            static fn DoAuthenticate(challenge: __il::Gc<__il::Il2CppString>, request: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            static fn EnsureModules();
            static fn PreAuthenticate(request: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
        }
    }
}
