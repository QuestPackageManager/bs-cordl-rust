use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemRenderSpace")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemRenderSpace")]
    enum ParticleSystemRenderSpace: i32 {
        Facing = 3i32,
        Local = 2i32,
        Velocity = 4i32,
        View = 0i32,
        World = 1i32,
    }
}
