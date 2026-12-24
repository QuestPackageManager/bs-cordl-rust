use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IMask")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IMask", feature = "UnityEngine+UI+IMask")]
    interface IMask, contract = IMask_Methods {
        methods {
            virtual(0) fn Enabled() -> bool;
            virtual(1) fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
        }
    }
}
