use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SelectionCaret")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SelectionCaret", feature = "TMPro+TMP_SelectionCaret")]
    class TMP_SelectionCaret: crate::UnityEngine::UI::MaskableGraphic, marker = UnityObject {
        methods {
            virtual(59) fn Cull(clipRect: crate::UnityEngine::Rect, validRect: bool);
            ctor fn New();
            virtual(41) fn UpdateGeometry();
            inst fn _ctor() = ".ctor";
        }
    }
}
