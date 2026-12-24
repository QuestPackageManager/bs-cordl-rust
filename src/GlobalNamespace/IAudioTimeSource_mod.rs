use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAudioTimeSource")]
cordl_type! {
    #[il2cpp("", "IAudioTimeSource", feature = "IAudioTimeSource")]
    interface IAudioTimeSource, contract = IAudioTimeSource_Methods {
        types {
            #[cfg(feature = "IAudioTimeSource+State")]
            pub State = crate::GlobalNamespace::IAudioTimeSource_State;
        }
        methods {
            virtual(5) fn get_isReady() -> bool;
            virtual(1) fn get_lastFrameDeltaSongTime() -> f32;
            virtual(2) fn get_songEndTime() -> f32;
            virtual(3) fn get_songLength() -> f32;
            virtual(0) fn get_songTime() -> f32;
            virtual(6) fn get_state() -> crate::GlobalNamespace::IAudioTimeSource_State;
            virtual(4) fn get_timeScale() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_IAudioTimeSource+State")]
cordl_type! {
    #[il2cpp("", "IAudioTimeSource/State")]
    enum IAudioTimeSource_State: i32 {
        Paused = 1i32,
        Playing = 0i32,
        Stopped = 2i32,
    }
}
