use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StringExtensions")]
cordl_type! {
    #[il2cpp("", "StringExtensions", feature = "StringExtensions")]
    class StringExtensions: __il::Il2CppObject {
        methods {
            static fn AnyContains(stringArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, value: __il::Gc<__il::Il2CppString>, stringComparison: crate::System::StringComparison) -> bool;
            static fn Contains(source: __il::Gc<__il::Il2CppString>, substring: __il::Gc<__il::Il2CppString>, comp: crate::System::StringComparison) -> bool;
            static fn Truncate(s: __il::Gc<__il::Il2CppString>, length: i32, appendEllipsis: bool) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
