use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingActivationContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingActivationContext", feature = "UnityEngine+UIElements+BindingActivationContext")]
    struct BindingActivationContext {
        fields {
            pub m_TargetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_BindingId: crate::UnityEngine::UIElements::BindingId,
        }
        methods {
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) = ".ctor";
        }
    }
}
