use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VisibleLightFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VisibleLightFlags")]
    enum VisibleLightFlags: i32 {
        ForcedVisible = 4i32,
        IntersectsFarPlane = 2i32,
        IntersectsNearPlane = 1i32,
    }
}
