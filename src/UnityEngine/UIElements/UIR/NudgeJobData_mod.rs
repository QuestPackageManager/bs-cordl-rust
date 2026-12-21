use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+NudgeJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "NudgeJobData", feature = "UnityEngine+UIElements+UIR+NudgeJobData")]
    struct NudgeJobData {
        fields {
            pub headSrc: crate::System::IntPtr,
            pub headDst: crate::System::IntPtr,
            pub headCount: i32,
            pub tailSrc: crate::System::IntPtr,
            pub tailDst: crate::System::IntPtr,
            pub tailCount: i32,
            pub transform: crate::UnityEngine::Matrix4x4,
            pub keepZ: i32,
        }
    }
}
