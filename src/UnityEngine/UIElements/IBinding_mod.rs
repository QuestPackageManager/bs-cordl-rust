use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IBinding", feature = "UnityEngine+UIElements+IBinding")]
    interface IBinding, contract = IBinding_Methods {
        methods {
            virtual(0) fn PreUpdate();
            virtual(2) fn Release();
            virtual(1) fn Update();
        }
    }
}
