use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+NtlmSettings")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "NtlmSettings", feature = "Mono+Security+Protocol+Ntlm+NtlmSettings")]
    class NtlmSettings: __il::Il2CppObject {
        methods {
            static fn get_DefaultAuthLevel() -> crate::Mono::Security::Protocol::Ntlm::NtlmAuthLevel;
        }
    }
}
