use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PaniniProjection")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PaniniProjection", feature = "UnityEngine+Rendering+Universal+PaniniProjection")]
    class PaniniProjection: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub distance: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub cropToFit: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
