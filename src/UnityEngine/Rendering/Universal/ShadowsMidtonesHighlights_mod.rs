use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShadowsMidtonesHighlights")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShadowsMidtonesHighlights", feature = "UnityEngine+Rendering+Universal+ShadowsMidtonesHighlights")]
    class ShadowsMidtonesHighlights: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub shadows: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
            pub midtones: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
            pub highlights: __il::Gc<crate::UnityEngine::Rendering::Vector4Parameter>,
            pub shadowsStart: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub shadowsEnd: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub highlightsStart: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub highlightsEnd: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
