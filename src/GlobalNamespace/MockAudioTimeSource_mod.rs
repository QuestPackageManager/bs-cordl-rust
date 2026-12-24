use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockAudioTimeSource")]
cordl_type! {
    #[il2cpp("", "MockAudioTimeSource", feature = "MockAudioTimeSource")]
    class MockAudioTimeSource: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAudioTimeSource,
        }
        fields {
            pub _songTime_k__BackingField: f32,
            pub _lastFrameDeltaSongTime_k__BackingField: f32,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_isReady() -> bool;
            inst fn get_lastFrameDeltaSongTime() -> f32;
            inst fn get_songEndTime() -> f32;
            inst fn get_songLength() -> f32;
            inst fn get_songTime() -> f32;
            inst fn get_state() -> crate::GlobalNamespace::IAudioTimeSource_State;
            inst fn get_timeScale() -> f32;
            inst fn set_lastFrameDeltaSongTime(value: f32);
            inst fn set_songTime(value: f32);
        }
    }
}
