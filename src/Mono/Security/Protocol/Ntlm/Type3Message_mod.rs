use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+Type3Message")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "Type3Message", feature = "Mono+Security+Protocol+Ntlm+Type3Message")]
    class Type3Message: crate::Mono::Security::Protocol::Ntlm::MessageBase {
        fields {
            pub _level: crate::Mono::Security::Protocol::Ntlm::NtlmAuthLevel,
            pub _challenge: __il::Gc<__il::Il2CppArray<u8>>,
            pub _host: __il::Gc<__il::Il2CppString>,
            pub _domain: __il::Gc<__il::Il2CppString>,
            pub _username: __il::Gc<__il::Il2CppString>,
            pub _password: __il::Gc<__il::Il2CppString>,
            pub _type2: __il::Gc<crate::Mono::Security::Protocol::Ntlm::Type2Message>,
            pub _lm: __il::Gc<__il::Il2CppArray<u8>>,
            pub _nt: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Decode(message: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn DecodeString(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn EncodeString(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn Finalize();
            virtual(5) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(type2: __il::Gc<crate::Mono::Security::Protocol::Ntlm::Type2Message>);
            inst fn _ctor(type2: __il::Gc<crate::Mono::Security::Protocol::Ntlm::Type2Message>) = ".ctor";
            inst fn set_Domain(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Password(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Username(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
