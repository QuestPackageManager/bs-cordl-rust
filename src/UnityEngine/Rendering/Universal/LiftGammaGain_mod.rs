use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LiftGammaGain")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LiftGammaGain", feature = "UnityEngine+Rendering+Universal+LiftGammaGain")]
    class LiftGammaGain: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub lift: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
            pub gamma: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
            pub gain: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
