use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Http+NtlmSession")]
cordl_type! {
    #[il2cpp("Mono.Http", "NtlmSession", feature = "Mono+Http+NtlmSession")]
    class NtlmSession: __il::Il2CppObject {
        fields {
            pub message: __il::Gc<crate::Mono::Security::Protocol::Ntlm::MessageBase>,
        }
        methods {
            inst fn Authenticate(challenge: __il::Gc<__il::Il2CppString>, webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
