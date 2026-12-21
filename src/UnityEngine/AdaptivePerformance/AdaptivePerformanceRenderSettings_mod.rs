use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AdaptivePerformance+AdaptivePerformanceRenderSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.AdaptivePerformance", "AdaptivePerformanceRenderSettings", feature = "UnityEngine+AdaptivePerformance+AdaptivePerformanceRenderSettings")]
    class AdaptivePerformanceRenderSettings: __il::Il2CppObject {
        methods {
            static fn get_AntiAliasingQualityBias() -> i32;
            static fn get_DecalsDrawDistance() -> f32;
            static fn get_LutBias() -> f32;
            static fn get_MainLightShadowCascadesCountBias() -> i32;
            static fn get_MainLightShadowmapResolutionMultiplier() -> f32;
            static fn get_MaxShadowDistanceMultiplier() -> f32;
            static fn get_RenderScaleMultiplier() -> f32;
            static fn get_ShadowQualityBias() -> i32;
            static fn get_SkipDynamicBatching() -> bool;
            static fn get_SkipFrontToBackSorting() -> bool;
            static fn get_SkipTransparentObjects() -> bool;
        }
    }
}
