use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+HapticClipPlayer")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "HapticClipPlayer", feature = "Oculus+Haptics+HapticClipPlayer")]
    class HapticClipPlayer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _clipId: i32,
            pub _playerId: i32,
            pub _haptics: __il::Gc<crate::Oculus::Haptics::Haptics>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(6) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New_0();
            ctor fn New_HapticClip1(clip: __il::Gc<crate::Oculus::Haptics::HapticClip>);
            inst fn Pause();
            inst fn Play(controller: crate::Oculus::Haptics::Controller);
            inst fn Resume();
            inst fn Seek(_cordl_time: f32);
            virtual(5) fn SetHaptics();
            inst fn Stop();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HapticClip1(clip: __il::Gc<crate::Oculus::Haptics::HapticClip>) = ".ctor";
            inst fn get_amplitude() -> f32;
            inst fn get_clipDuration() -> f32;
            inst fn get_frequencyShift() -> f32;
            inst fn get_isLooping() -> bool;
            inst fn get_priority() -> u32;
            inst fn set_amplitude(value: f32);
            inst fn set_clip(value: __il::Gc<crate::Oculus::Haptics::HapticClip>);
            inst fn set_frequencyShift(value: f32);
            inst fn set_isLooping(value: bool);
            inst fn set_priority(value: u32);
        }
    }
}
