use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ColorCurves")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ColorCurves", feature = "UnityEngine+Rendering+Universal+ColorCurves")]
    class ColorCurves: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub master: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub red: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub green: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub blue: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub hueVsHue: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub hueVsSat: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub satVsSat: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
            pub lumVsSat: __il::Gc<crate::UnityEngine::Rendering::TextureCurveParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
