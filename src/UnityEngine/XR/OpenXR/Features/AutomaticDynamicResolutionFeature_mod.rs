use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+AutomaticDynamicResolutionFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "AutomaticDynamicResolutionFeature", feature = "UnityEngine+XR+OpenXR+Features+AutomaticDynamicResolutionFeature")]
    class AutomaticDynamicResolutionFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x6c, marker = UnityObject {
        fields {
            pub m_MinResolutionScalar: f32,
            pub m_MaxResolutionScalar: f32,
        }
        consts {
            k_DynamicResolutionFeatureId: &'static str = "com.unity.openxr.feature.ViewportDynamicResolution";
            k_InitialMaxResolutionScalar: f32 = 1f32;
            k_InitialMinResolutionScalar: f32 = 0.05f32;
            k_Library: &'static str = "UnityOpenXR";
            k_OpenXRRequestedExtensions: &'static str = "XR_META_recommended_layer_resolution XR_ANDROID_recommended_resolution";
            k_UIName: &'static str = "Automatic Viewport Dynamic Resolution";
            maxResolutionScalarLimit: f32 = 2f32;
            minResolutionScalarLimit: f32 = 0.05f32;
        }
        methods {
            static fn Internal_IsAutomaticDynamicResolutionScalingSupported() -> bool;
            static fn Internal_SetMinMaxScalerResolution(min: f32, max: f32);
            static fn Internal_SetUsingSuggestedResolutionScale(usingSuggestedScale: bool);
            static fn IsAutomaticDynamicResolutionScalingSupported() -> bool;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            static fn SetUsingSuggestedResolutionScale(usingSuggestedScale: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_maxResolutionScalar() -> f32;
            inst fn get_minResolutionScalar() -> f32;
            static fn get_usingSuggestedResolutionScale() -> bool;
            inst fn set_maxResolutionScalar(value: f32);
            inst fn set_minResolutionScalar(value: f32);
            static fn set_usingSuggestedResolutionScale(value: bool);
        }
    }
}
