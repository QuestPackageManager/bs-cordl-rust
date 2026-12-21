use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIScrollGroup")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIScrollGroup", feature = "UnityEngine+GUIScrollGroup")]
    class GUIScrollGroup: crate::UnityEngine::GUILayoutGroup {
        fields {
            pub calcMinWidth: f32,
            pub calcMaxWidth: f32,
            pub calcMinHeight: f32,
            pub calcMaxHeight: f32,
            pub clientWidth: f32,
            pub clientHeight: f32,
            pub allowHorizontalScroll: bool,
            pub allowVerticalScroll: bool,
            pub needsHorizontalScrollbar: bool,
            pub needsVerticalScrollbar: bool,
            pub horizontalScrollbar: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub verticalScrollbar: __il::Gc<crate::UnityEngine::GUIStyle>,
        }
        methods {
            virtual(9) fn CalcHeight();
            virtual(8) fn CalcWidth();
            ctor fn New();
            virtual(10) fn SetHorizontal(x: f32, width: f32);
            virtual(11) fn SetVertical(y: f32, height: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
