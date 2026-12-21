use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+KeyBuilder")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "KeyBuilder", feature = "Mono+Security+Cryptography+KeyBuilder")]
    class KeyBuilder: __il::Il2CppObject {
        methods {
            static fn IV(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Key(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn get_Rng() -> __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>;
        }
    }
}
