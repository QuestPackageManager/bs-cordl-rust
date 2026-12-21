use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalPostProcessingData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalPostProcessingData", feature = "UnityEngine+Rendering+Universal+UniversalPostProcessingData")]
    class UniversalPostProcessingData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub isEnabled: bool,
            pub gradingMode: crate::UnityEngine::Rendering::Universal::ColorGradingMode,
            pub lutSize: i32,
            pub useFastSRGBLinearConversion: bool,
            pub supportScreenSpaceLensFlare: bool,
            pub supportDataDrivenLensFlare: bool,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
