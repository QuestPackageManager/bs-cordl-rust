use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartMiddleEndButtonsGroup")]
cordl_type! {
    #[il2cpp("", "StartMiddleEndButtonsGroup", feature = "StartMiddleEndButtonsGroup")]
    class StartMiddleEndButtonsGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutController,
        }
        methods {
            ctor fn New();
            inst fn SetLayoutHorizontal();
            inst fn SetLayoutVertical();
            inst fn _ctor() = ".ctor";
        }
    }
}
