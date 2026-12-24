use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ILayoutSelfController")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ILayoutSelfController", feature = "UnityEngine+UI+ILayoutSelfController")]
    interface ILayoutSelfController, contract = ILayoutSelfController_Methods {
        implements {
            crate::UnityEngine::UI::ILayoutController,
        }
    }
}
