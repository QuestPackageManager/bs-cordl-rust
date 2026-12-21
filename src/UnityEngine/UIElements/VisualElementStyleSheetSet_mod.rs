use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementStyleSheetSet")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementStyleSheetSet", feature = "UnityEngine+UIElements+VisualElementStyleSheetSet")]
    struct VisualElementStyleSheetSet {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::VisualElementStyleSheetSet>,
        }
        fields {
            pub m_Element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            inst fn Add(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VisualElementStyleSheetSet0(other: crate::UnityEngine::UIElements::VisualElementStyleSheetSet) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Insert(index: i32, styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
            inst fn Remove(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>) -> bool;
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_count() -> i32;
        }
    }
}
