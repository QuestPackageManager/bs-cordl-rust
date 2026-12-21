use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AppliedOffsetMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AppliedOffsetMode")]
    enum AppliedOffsetMode: i32 {
        NoRootTransform = 0i32,
        SceneOffset = 2i32,
        SceneOffsetEditor = 5i32,
        SceneOffsetLegacy = 4i32,
        SceneOffsetLegacyEditor = 6i32,
        TransformOffset = 1i32,
        TransformOffsetLegacy = 3i32,
    }
}
