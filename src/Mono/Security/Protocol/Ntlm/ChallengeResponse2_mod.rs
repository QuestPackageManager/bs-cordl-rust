use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+ChallengeResponse2")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "ChallengeResponse2", feature = "Mono+Security+Protocol+Ntlm+ChallengeResponse2")]
    class ChallengeResponse2: __il::Il2CppObject {
        methods {
            static fn Compute(type2: __il::Gc<crate::Mono::Security::Protocol::Ntlm::Type2Message>, level: crate::Mono::Security::Protocol::Ntlm::NtlmAuthLevel, username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>, lm: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, ntlm: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>);
            static fn Compute_LM(password: __il::Gc<__il::Il2CppString>, challenge: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Compute_NTLM(password: __il::Gc<__il::Il2CppString>, challenge: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Compute_NTLM_Password(password: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Compute_NTLMv2(type2: __il::Gc<crate::Mono::Security::Protocol::Ntlm::Type2Message>, username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Compute_NTLMv2_Session(password: __il::Gc<__il::Il2CppString>, challenge: __il::Gc<__il::Il2CppArray<u8>>, lm: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, ntlm: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>);
            static fn GetResponse(challenge: __il::Gc<__il::Il2CppArray<u8>>, pwd: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn PasswordToKey(password: __il::Gc<__il::Il2CppString>, position: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn PrepareDESKey(key56bits: __il::Gc<__il::Il2CppArray<u8>>, position: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
