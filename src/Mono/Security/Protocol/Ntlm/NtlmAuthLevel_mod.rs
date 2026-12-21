use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+NtlmAuthLevel")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "NtlmAuthLevel")]
    enum NtlmAuthLevel: i32 {
        LM_and_NTLM = 0i32,
        LM_and_NTLM_and_try_NTLMv2_Session = 1i32,
        NTLM_only = 2i32,
        NTLMv2_only = 3i32,
    }
}
