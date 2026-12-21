use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyCache")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyCache", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyCache")]
    class StylePropertyCache: __il::Il2CppObject {
        methods {
            static fn TryGetNonTerminalValue(name: __il::Gc<__il::Il2CppString>, syntax: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn TryGetSyntax(name: __il::Gc<__il::Il2CppString>, syntax: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
