use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Authenticode+PrivateKey")]
cordl_type! {
    #[il2cpp("Mono.Security.Authenticode", "PrivateKey", feature = "Mono+Security+Authenticode+PrivateKey")]
    class PrivateKey: __il::Il2CppObject {
        fields {
            pub encrypted: bool,
            pub rsa: __il::Gc<crate::System::Security::Cryptography::RSA>,
            pub weak: bool,
            pub keyType: i32,
        }
        methods {
            static fn CreateFromFile_Il2CppString0(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::Authenticode::PrivateKey> = "CreateFromFile";
            static fn CreateFromFile_Il2CppString1(filename: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::Authenticode::PrivateKey> = "CreateFromFile";
            inst fn Decode(pvk: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn DeriveKey(salt: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_RSA() -> __il::Gc<crate::System::Security::Cryptography::RSA>;
        }
    }
}
