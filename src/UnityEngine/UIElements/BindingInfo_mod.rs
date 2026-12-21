use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingInfo", feature = "UnityEngine+UIElements+BindingInfo")]
    struct BindingInfo {
        fields {
            pub _targetElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _bindingId_k__BackingField: crate::UnityEngine::UIElements::BindingId,
            pub _binding_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Binding>,
        }
        methods {
            static fn FromBindingData(bindingData: __il::ByRef<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>) -> crate::UnityEngine::UIElements::BindingInfo;
            static fn FromRequest(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, targetPath: __il::ByRef<crate::Unity::Properties::PropertyPath>, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>) -> crate::UnityEngine::UIElements::BindingInfo;
            inst fn _ctor(targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>) = ".ctor";
            inst fn get_binding() -> __il::Gc<crate::UnityEngine::UIElements::Binding>;
        }
    }
}
