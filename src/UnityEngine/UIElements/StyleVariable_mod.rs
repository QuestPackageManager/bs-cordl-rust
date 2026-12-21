use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleVariable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleVariable", feature = "UnityEngine+UIElements+StyleVariable")]
    struct StyleVariable {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>) = ".ctor";
        }
    }
}
