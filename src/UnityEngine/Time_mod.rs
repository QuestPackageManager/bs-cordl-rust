use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Time")]
cordl_type! {
    #[il2cpp("UnityEngine", "Time", feature = "UnityEngine+Time")]
    class Time: __il::Il2CppObject {
        methods {
            static fn get_captureDeltaTime() -> f32;
            static fn get_captureFramerate() -> i32;
            static fn get_deltaTime() -> f32;
            static fn get_fixedDeltaTime() -> f32;
            static fn get_fixedUnscaledTime() -> f32;
            static fn get_frameCount() -> i32;
            static fn get_inFixedTimeStep() -> bool;
            static fn get_maximumDeltaTime() -> f32;
            static fn get_realtimeSinceStartup() -> f32;
            static fn get_realtimeSinceStartupAsDouble() -> f64;
            static fn get_renderedFrameCount() -> i32;
            static fn get_smoothDeltaTime() -> f32;
            static fn get_time() -> f32;
            static fn get_timeAsDouble() -> f64;
            static fn get_timeAsRational() -> crate::Unity::IntegerTime::RationalTime;
            static fn get_timeAsRational_Injected(ret: __il::ByRefMut<crate::Unity::IntegerTime::RationalTime>);
            static fn get_timeScale() -> f32;
            static fn get_timeSinceLevelLoad() -> f32;
            static fn get_unscaledDeltaTime() -> f32;
            static fn get_unscaledTime() -> f32;
            static fn set_captureDeltaTime(value: f32);
            static fn set_captureFramerate(value: i32);
            static fn set_fixedDeltaTime(value: f32);
            static fn set_timeScale(value: f32);
        }
    }
}
