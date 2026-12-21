use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementListPool")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementListPool", feature = "UnityEngine+UIElements+VisualElementListPool")]
    class VisualElementListPool: __il::Il2CppObject {
        methods {
            static fn Copy(elements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            static fn Get(initialCapacity: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            static fn Release(elements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
        }
    }
}
