use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingUtility", feature = "UnityEngine+UIElements+DataBindingUtility")]
    class DataBindingUtility: __il::Il2CppObject {
        methods {
            static fn TryGetBinding(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, bindingInfo: __il::ByRefMut<crate::UnityEngine::UIElements::BindingInfo>) -> bool;
        }
    }
}
