use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+ChallengeResponse")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "ChallengeResponse", feature = "Mono+Security+Protocol+Ntlm+ChallengeResponse")]
    class ChallengeResponse: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposed: bool,
            pub _challenge: __il::Gc<__il::Il2CppArray<u8>>,
            pub _lmpwd: __il::Gc<__il::Il2CppArray<u8>>,
            pub _ntpwd: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn GetResponse(pwd: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppArray1(password: __il::Gc<__il::Il2CppString>, challenge: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn PasswordToKey(password: __il::Gc<__il::Il2CppString>, position: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn PrepareDESKey(key56bits: __il::Gc<__il::Il2CppArray<u8>>, position: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(password: __il::Gc<__il::Il2CppString>, challenge: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_LM() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_NT() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_Challenge(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_Password(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
