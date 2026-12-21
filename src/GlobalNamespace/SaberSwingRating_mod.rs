use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberSwingRating")]
cordl_type! {
    #[il2cpp("", "SaberSwingRating", feature = "SaberSwingRating")]
    class SaberSwingRating: __il::Il2CppObject {
        consts {
            kAfterCutAngleFor1Rating: f32 = 60f32;
            kBeforeCutAngleFor1Rating: f32 = 100f32;
            kMaxAfterCutSwingDuration: f32 = 0.4f32;
            kMaxBeforeCutSwingDuration: f32 = 0.4f32;
            kMaxNormalAngleDiff: f32 = 90f32;
            kToleranceNormalAngleDiff: f32 = 75f32;
        }
        methods {
            static fn AfterCutStepRating(angleDiff: f32, normalDiff: f32) -> f32;
            static fn BeforeCutStepRating(angleDiff: f32, normalDiff: f32) -> f32;
            static fn NormalRating(normalDiff: f32) -> f32;
        }
    }
}
