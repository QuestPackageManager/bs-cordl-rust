use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+HapticSource")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "HapticSource", feature = "Oculus+Haptics+HapticSource")]
    class HapticSource: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub _player: __il::Gc<crate::Oculus::Haptics::HapticClipPlayer>,
            pub _clip: __il::Gc<crate::Oculus::Haptics::HapticClip>,
            pub _controller: crate::Oculus::Haptics::Controller,
            pub _loop: bool,
            pub _amplitude: f32,
            pub _frequencyShift: f32,
            pub _priority: u32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            virtual(6) fn OnDestroy();
            inst fn Pause();
            inst fn Play_0() = "Play";
            inst fn Play_Controller1(controller: crate::Oculus::Haptics::Controller) = "Play";
            inst fn Resume();
            inst fn Seek(_cordl_time: f32);
            inst fn Stop();
            inst fn SyncSerializedFieldsToPlayer();
            inst fn _ctor() = ".ctor";
            inst fn get_amplitude() -> f32;
            inst fn get_clipDuration() -> f32;
            inst fn get_frequencyShift() -> f32;
            inst fn get_loop() -> bool;
            inst fn get_priority() -> u32;
            inst fn set_amplitude(value: f32);
            inst fn set_clip(value: __il::Gc<crate::Oculus::Haptics::HapticClip>);
            inst fn set_controller(value: crate::Oculus::Haptics::Controller);
            inst fn set_frequencyShift(value: f32);
            inst fn set_loop(value: bool);
            inst fn set_priority(value: u32);
        }
    }
}
