use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SortingCriteria")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SortingCriteria")]
    enum SortingCriteria: i32 {
        BackToFront = 4i32,
        CanvasOrder = 32i32,
        CommonOpaque = 59i32,
        CommonTransparent = 23i32,
        None = 0i32,
        OptimizeStateChanges = 16i32,
        QuantizedFrontToBack = 8i32,
        RenderQueue = 2i32,
        RendererPriority = 64i32,
        SortingLayer = 1i32,
    }
}
