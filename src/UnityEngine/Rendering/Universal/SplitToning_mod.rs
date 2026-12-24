use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+SplitToning")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "SplitToning", feature = "UnityEngine+Rendering+Universal+SplitToning")]
    class SplitToning: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub shadows: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub highlights: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub balance: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
