use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CustomBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CustomBinding", feature = "UnityEngine+UIElements+CustomBinding")]
    class CustomBinding: crate::UnityEngine::UIElements::Binding, contract = CustomBinding_Methods {
        methods {
            virtual(7) fn Update(context: __il::ByRef<crate::UnityEngine::UIElements::BindingContext>) -> crate::UnityEngine::UIElements::BindingResult;
        }
    }
}
