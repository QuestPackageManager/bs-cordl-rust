use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderDataFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderDataFlags")]
    enum RenderDataFlags: i32 {
        HasExtraData = 8i32,
        HasExtraMeshes = 16i32,
        IsGroupTransform = 2i32,
        IsIgnoringDynamicColorHint = 4i32,
        IsInChain = 1i32,
    }
}
