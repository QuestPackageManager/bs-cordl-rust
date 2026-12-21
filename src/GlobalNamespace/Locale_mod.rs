use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Locale")]
cordl_type! {
    #[il2cpp("", "Locale", feature = "Locale")]
    class Locale: __il::Il2CppObject {
        methods {
            static fn GetText_Il2CppArray1(fmt: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetText";
            static fn GetText_Il2CppString0(msg: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetText";
        }
    }
}
