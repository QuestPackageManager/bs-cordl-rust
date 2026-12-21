use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionTest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionTest")]
    enum OcclusionTest: i32 {
        None = 0i32,
        TestAll = 1i32,
        TestCulled = 2i32,
    }
}
