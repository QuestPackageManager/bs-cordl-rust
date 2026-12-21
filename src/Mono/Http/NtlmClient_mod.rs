use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Http+NtlmClient")]
cordl_type! {
    #[il2cpp("Mono.Http", "NtlmClient", feature = "Mono+Http+NtlmClient")]
    class NtlmClient: __il::Il2CppObject {
        implements {
            crate::System::Net::IAuthenticationModule,
        }
        methods {
            inst fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            ctor fn New();
            inst fn PreAuthenticate(webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            inst fn _ctor() = ".ctor";
            inst fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
