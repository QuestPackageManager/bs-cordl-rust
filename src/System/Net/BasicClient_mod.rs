use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+BasicClient")]
cordl_type! {
    #[il2cpp("System.Net", "BasicClient", feature = "System+Net+BasicClient")]
    class BasicClient: __il::Il2CppObject {
        implements {
            crate::System::Net::IAuthenticationModule,
        }
        methods {
            inst fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            static fn GetBytes(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn InternalAuthenticate(webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            ctor fn New();
            inst fn PreAuthenticate(webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            inst fn _ctor() = ".ctor";
            inst fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
