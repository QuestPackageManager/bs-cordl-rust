use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LensDistortion")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LensDistortion", feature = "UnityEngine+Rendering+Universal+LensDistortion")]
    class LensDistortion: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub xMultiplier: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub yMultiplier: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub center: __il::Gc<crate::UnityEngine::Rendering::Vector2Parameter>,
            pub scale: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
