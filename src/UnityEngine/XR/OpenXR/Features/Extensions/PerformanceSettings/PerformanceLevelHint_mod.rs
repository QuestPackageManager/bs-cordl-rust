use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+PerformanceLevelHint"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "PerformanceLevelHint")]
    enum PerformanceLevelHint: i32 {
        Boost = 75i32,
        PowerSavings = 0i32,
        SustainedHigh = 50i32,
        SustainedLow = 25i32,
    }
}
