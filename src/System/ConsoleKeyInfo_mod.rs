use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ConsoleKeyInfo")]
cordl_type! {
    #[il2cpp("System", "ConsoleKeyInfo", feature = "System+ConsoleKeyInfo")]
    struct ConsoleKeyInfo {
        fields {
            pub _keyChar: u16,
            pub _key: crate::System::ConsoleKey,
            pub _mods: crate::System::ConsoleModifiers,
        }
        methods {
            inst fn Equals_ConsoleKeyInfo1(obj: crate::System::ConsoleKeyInfo) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(keyChar: char, key: crate::System::ConsoleKey, shift: bool, alt: bool, control: bool) = ".ctor";
            inst fn get_Key() -> crate::System::ConsoleKey;
            inst fn get_KeyChar() -> char;
        }
    }
}
