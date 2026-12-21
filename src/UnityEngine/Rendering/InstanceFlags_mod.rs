use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceFlags")]
    enum InstanceFlags: u8 {
        AffectsLightmaps = 1u8,
        HasProgressiveLod = 8u8,
        IsShadowsOff = 2u8,
        IsShadowsOnly = 4u8,
        None = 0u8,
        SmallMeshCulling = 16u8,
    }
}
