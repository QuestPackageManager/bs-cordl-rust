use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+WhiteBalance")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "WhiteBalance", feature = "UnityEngine+Rendering+Universal+WhiteBalance")]
    class WhiteBalance: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub temperature: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub tint: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
