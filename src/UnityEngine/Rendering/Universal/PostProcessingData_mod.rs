use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessingData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessingData", feature = "UnityEngine+Rendering+Universal+PostProcessingData")]
    struct PostProcessingData {
        fields {
            pub frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
        }
        methods {
            inst fn _ctor(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = ".ctor";
            inst fn get_gradingMode() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ColorGradingMode>;
            inst fn get_lutSize() -> __il::ByRefMut<i32>;
            inst fn get_supportDataDrivenLensFlare() -> __il::ByRefMut<bool>;
            inst fn get_supportScreenSpaceLensFlare() -> __il::ByRefMut<bool>;
            inst fn get_universalPostProcessingData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>;
            inst fn get_useFastSRGBLinearConversion() -> __il::ByRefMut<bool>;
        }
    }
}
