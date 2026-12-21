use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+DigestClient")]
cordl_type! {
    #[il2cpp("System.Net", "DigestClient", feature = "System+Net+DigestClient")]
    class DigestClient: __il::Il2CppObject {
        implements {
            crate::System::Net::IAuthenticationModule,
        }
        methods {
            inst fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            static fn CheckExpired(count: i32);
            ctor fn New();
            inst fn PreAuthenticate(webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            inst fn _ctor() = ".ctor";
            inst fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
            static fn get_Cache() -> __il::Gc<crate::System::Collections::Hashtable>;
        }
    }
}
