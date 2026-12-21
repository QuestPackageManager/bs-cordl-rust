use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingTarget")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingTarget", feature = "UnityEngine+UIElements+BindingTarget")]
    struct BindingTarget {
        fields {
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub bindingId: crate::UnityEngine::UIElements::BindingId,
        }
        methods {
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) = ".ctor";
        }
    }
}
