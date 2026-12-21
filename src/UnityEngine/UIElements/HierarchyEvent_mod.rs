use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HierarchyEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HierarchyEvent", feature = "UnityEngine+UIElements+HierarchyEvent")]
    class HierarchyEvent: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeType: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
