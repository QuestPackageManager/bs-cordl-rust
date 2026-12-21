use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryExtensions", feature = "UnityEngine+UIElements+UQueryExtensions")]
    class UQueryExtensions: __il::Il2CppObject {
        methods {
            static fn Q_Il2CppArray0(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, name: __il::Gc<__il::Il2CppString>, classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Q";
            static fn Q_Il2CppString1<T>(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, name: __il::Gc<__il::Il2CppString>, className: __il::Gc<__il::Il2CppString>) -> T = "Q";
            static fn Q_Il2CppString2(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, name: __il::Gc<__il::Il2CppString>, className: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Q";
            static fn Query_Il2CppArray0<T>(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, name: __il::Gc<__il::Il2CppString>, classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T> = "Query";
            static fn Query_Il2CppString1<T>(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, name: __il::Gc<__il::Il2CppString>, className: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T> = "Query";
        }
    }
}
