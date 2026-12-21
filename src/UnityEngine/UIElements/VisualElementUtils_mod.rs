use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementUtils", feature = "UnityEngine+UIElements+VisualElementUtils")]
    class VisualElementUtils: __il::Il2CppObject {
        methods {
            static fn AssignInspectorStyleIfNecessary(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, classNameToEnable: __il::Gc<__il::Il2CppString>);
            static fn GetFoldoutDepth(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> i32;
            static fn GetUniqueName(nameBase: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
