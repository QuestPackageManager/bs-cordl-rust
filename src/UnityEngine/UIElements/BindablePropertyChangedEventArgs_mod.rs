use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindablePropertyChangedEventArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindablePropertyChangedEventArgs", feature = "UnityEngine+UIElements+BindablePropertyChangedEventArgs")]
    struct BindablePropertyChangedEventArgs {
        fields {
            pub m_PropertyName: crate::UnityEngine::UIElements::BindingId,
        }
        methods {
            inst fn _ctor(propertyName: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) = ".ctor";
            inst fn get_propertyName() -> crate::UnityEngine::UIElements::BindingId;
        }
    }
}
