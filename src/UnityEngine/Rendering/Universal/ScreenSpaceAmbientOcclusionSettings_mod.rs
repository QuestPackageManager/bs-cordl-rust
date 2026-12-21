use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings")]
    class ScreenSpaceAmbientOcclusionSettings: __il::Il2CppObject {
        fields {
            pub AOMethod: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_AOMethodOptions,
            pub Downsample: bool,
            pub AfterOpaque: bool,
            pub Source: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_DepthSource,
            pub NormalSamples: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_NormalQuality,
            pub Intensity: f32,
            pub DirectLightingStrength: f32,
            pub Radius: f32,
            pub Samples: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_AOSampleOption,
            pub BlurQuality: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_BlurQualityOptions,
            pub Falloff: f32,
            pub SampleCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+AOMethodOptions")]
            pub AOMethodOptions = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_AOMethodOptions;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+AOSampleOption")]
            pub AOSampleOption = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_AOSampleOption;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+BlurQualityOptions")]
            pub BlurQualityOptions = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_BlurQualityOptions;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+DepthSource")]
            pub DepthSource = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_DepthSource;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+NormalQuality")]
            pub NormalQuality = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_NormalQuality;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+AOMethodOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings/AOMethodOptions")]
    enum ScreenSpaceAmbientOcclusionSettings_AOMethodOptions: i32 {
        BlueNoise = 0i32,
        InterleavedGradient = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+AOSampleOption"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings/AOSampleOption")]
    enum ScreenSpaceAmbientOcclusionSettings_AOSampleOption: i32 {
        High = 0i32,
        Low = 2i32,
        Medium = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+BlurQualityOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings/BlurQualityOptions")]
    enum ScreenSpaceAmbientOcclusionSettings_BlurQualityOptions: i32 {
        High = 0i32,
        Low = 2i32,
        Medium = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+DepthSource"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings/DepthSource")]
    enum ScreenSpaceAmbientOcclusionSettings_DepthSource: i32 {
        Depth = 0i32,
        DepthNormals = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionSettings+NormalQuality"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionSettings/NormalQuality")]
    enum ScreenSpaceAmbientOcclusionSettings_NormalQuality: i32 {
        High = 2i32,
        Low = 0i32,
        Medium = 1i32,
    }
}
