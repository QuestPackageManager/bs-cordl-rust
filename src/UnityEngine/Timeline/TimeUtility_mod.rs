use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeUtility", feature = "UnityEngine+Timeline+TimeUtility")]
    class TimeUtility: __il::Il2CppObject {
        methods {
            static fn FromFrames_f64_1(frames: f64, frameRate: f64) -> f64 = "FromFrames";
            static fn FromFrames_i32_0(frames: i32, frameRate: f64) -> f64 = "FromFrames";
            static fn GetAnimationClipLength(clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> f64;
            static fn GetClosestFrameRate(frameRate: f64) -> crate::UnityEngine::Playables::FrameRate;
            static fn GetEpsilon(_cordl_time: f64, frameRate: f64) -> f64;
            static fn NextFrame(_cordl_time: f64, frameRate: f64) -> i32;
            static fn NextFrameTime(_cordl_time: f64, frameRate: f64) -> f64;
            static fn OnFrameBoundary_f64_1(_cordl_time: f64, frameRate: f64, epsilon: f64) -> bool = "OnFrameBoundary";
            static fn OnFrameBoundary_f64_f64_0(_cordl_time: f64, frameRate: f64) -> bool = "OnFrameBoundary";
            static fn ParseTimeCode(timeCode: __il::Gc<__il::Il2CppString>, frameRate: f64, defaultValue: f64) -> f64;
            static fn ParseTimeSeconds(timeCode: __il::Gc<__il::Il2CppString>, frameRate: f64, defaultValue: f64) -> f64;
            static fn PreviousFrame(_cordl_time: f64, frameRate: f64) -> i32;
            static fn PreviousFrameTime(_cordl_time: f64, frameRate: f64) -> f64;
            static fn RemoveChar(str: __il::Gc<__il::Il2CppString>, charToRemoveFunc: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>) -> __il::Gc<__il::Il2CppString>;
            static fn RoundToFrame(_cordl_time: f64, frameRate: f64) -> f64;
            static fn TimeAsFrames(timeValue: f64, frameRate: f64, format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TimeAsTimeCode(timeValue: f64, frameRate: f64, format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToExactFrames(_cordl_time: f64, frameRate: f64) -> f64;
            static fn ToFrameRate(enumValue: crate::UnityEngine::Timeline::StandardFrameRates) -> crate::UnityEngine::Playables::FrameRate;
            static fn ToFrames(_cordl_time: f64, frameRate: f64) -> i32;
            static fn ToStandardFrameRate(rate: crate::UnityEngine::Playables::FrameRate, standard: __il::ByRefMut<crate::UnityEngine::Timeline::StandardFrameRates>) -> bool;
            static fn ValidateFrameRate(frameRate: f64);
        }
    }
}
