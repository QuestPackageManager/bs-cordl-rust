use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IBindingRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IBindingRequest", feature = "UnityEngine+UIElements+IBindingRequest")]
    interface IBindingRequest, contract = IBindingRequest_Methods {
        methods {
            virtual(0) fn Bind(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(1) fn Release();
        }
    }
}
