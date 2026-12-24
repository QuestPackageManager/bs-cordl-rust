use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ChromaticAberration")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ChromaticAberration", feature = "UnityEngine+Rendering+Universal+ChromaticAberration")]
    class ChromaticAberration: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
