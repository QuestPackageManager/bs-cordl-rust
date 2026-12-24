use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+MessageBase")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "MessageBase", feature = "Mono+Security+Protocol+Ntlm+MessageBase")]
    class MessageBase: __il::Il2CppObject, contract = MessageBase_Methods {
        fields {
            pub _type: i32,
            pub _flags: crate::Mono::Security::Protocol::Ntlm::NtlmFlags,
        }
        methods {
            inst fn CheckHeader(message: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            virtual(4) fn Decode(message: __il::Gc<__il::Il2CppArray<u8>>);
            abstract(5) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(messageType: i32);
            inst fn PrepareMessage(messageSize: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(messageType: i32) = ".ctor";
            inst fn get_Flags() -> crate::Mono::Security::Protocol::Ntlm::NtlmFlags;
            inst fn get_Type() -> i32;
            inst fn set_Flags(value: crate::Mono::Security::Protocol::Ntlm::NtlmFlags);
        }
    }
}
