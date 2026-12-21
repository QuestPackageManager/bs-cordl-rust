use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemRenderMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemRenderMode")]
    enum ParticleSystemRenderMode: i32 {
        Billboard = 0i32,
        HorizontalBillboard = 2i32,
        Mesh = 4i32,
        None = 5i32,
        Stretch = 1i32,
        VerticalBillboard = 3i32,
    }
}
