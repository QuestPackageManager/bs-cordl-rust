use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderDataFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderDataFlags")]
    enum RenderDataFlags: i32 {
        HasExtraData = 4i32,
        HasExtraMeshes = 8i32,
        IsClippingRectDirty = 64i32,
        IsGroupTransform = 1i32,
        IsIgnoringDynamicColorHint = 2i32,
        IsNestedRenderTreeRoot = 32i32,
        IsSubTreeQuad = 16i32,
    }
}
