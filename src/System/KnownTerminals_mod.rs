use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+KnownTerminals")]
cordl_type! {
    #[il2cpp("System", "KnownTerminals", feature = "System+KnownTerminals")]
    class KnownTerminals: __il::Il2CppObject {
        methods {
            static fn get_ansi() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn get_linux() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn get_xterm() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
