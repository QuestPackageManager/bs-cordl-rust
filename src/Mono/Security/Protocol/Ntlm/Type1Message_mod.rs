use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+Type1Message")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "Type1Message", feature = "Mono+Security+Protocol+Ntlm+Type1Message")]
    class Type1Message: crate::Mono::Security::Protocol::Ntlm::MessageBase {
        fields {
            pub _host: __il::Gc<__il::Il2CppString>,
            pub _domain: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(4) fn Decode(message: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_Domain(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Host(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
