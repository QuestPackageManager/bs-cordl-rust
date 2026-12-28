use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemBakeTextureOptions")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemBakeTextureOptions")]
    enum ParticleSystemBakeTextureOptions: i32 {
        BakeRotationAndScale = 1i32,
        BakePosition = 2i32,
        Default = 4i32,
        PerParticle = 8i32,
        IncludeParticleIndices = 16i32,
        ;
        PerVertex = Default,
    }
}
