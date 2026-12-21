use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+Type2Message")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "Type2Message", feature = "Mono+Security+Protocol+Ntlm+Type2Message")]
    class Type2Message: crate::Mono::Security::Protocol::Ntlm::MessageBase {
        fields {
            pub _nonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub _targetName: __il::Gc<__il::Il2CppString>,
            pub _targetInfo: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Decode(message: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(1) fn Finalize();
            virtual(5) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(message: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Nonce() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_TargetInfo() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_TargetName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
