use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ILayoutController")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ILayoutController", feature = "UnityEngine+UI+ILayoutController")]
    interface ILayoutController, contract = ILayoutController_Methods {
        methods {
            virtual(0) fn SetLayoutHorizontal();
            virtual(1) fn SetLayoutVertical();
        }
    }
}
