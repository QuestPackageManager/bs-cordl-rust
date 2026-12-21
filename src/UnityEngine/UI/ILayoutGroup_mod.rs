use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ILayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ILayoutGroup", feature = "UnityEngine+UI+ILayoutGroup")]
    interface ILayoutGroup {
        implements {
            crate::UnityEngine::UI::ILayoutController,
        }
    }
}
