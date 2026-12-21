use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeUpdatePhase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeUpdatePhase")]
    enum VisualTreeUpdatePhase: i32 {
        Animation = 2i32,
        Authoring = 7i32,
        Bindings = 0i32,
        Count = 8i32,
        DataBinding = 1i32,
        Layout = 4i32,
        Repaint = 6i32,
        Styles = 3i32,
        TransformClip = 5i32,
    }
}
