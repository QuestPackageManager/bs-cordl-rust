use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ColorLookup")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ColorLookup", feature = "UnityEngine+Rendering+Universal+ColorLookup")]
    class ColorLookup: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub texture: __il::Gc<crate::UnityEngine::Rendering::TextureParameter>,
            pub contribution: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn ValidateLUT() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
