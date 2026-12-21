use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+Haptics")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Haptics", feature = "Oculus+Haptics+Haptics")]
    class Haptics: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn CreateHapticPlayer() -> i32;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn EnsureInitialized() -> bool;
            virtual(1) fn Finalize();
            inst fn GetAmplitudeHapticPlayer(playerId: i32) -> f32;
            inst fn GetClipDuration(clipId: i32) -> f32;
            inst fn GetFrequencyShiftHapticPlayer(playerId: i32) -> f32;
            inst fn GetPriorityHapticPlayer(playerId: i32) -> u32;
            inst fn IsHapticPlayerLooping(playerId: i32) -> bool;
            static fn IsInitialized() -> bool;
            static fn IsPcmHapticsExtensionEnabled() -> bool;
            static fn IsSupportedPlatform() -> bool;
            inst fn LoadClip(clipJson: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn LoopHapticPlayer(playerId: i32, enabled: bool);
            static fn MapPriority(input: u32, inMin: i32, inMax: i32, outMin: i32, outMax: i32) -> u32;
            ctor fn New();
            inst fn PauseHapticPlayer(playerId: i32);
            static fn PlayCallback(context: crate::System::IntPtr, controller: crate::Oculus::Haptics::Ffi_Controller, duration: f32, amplitude: f32);
            inst fn PlayHapticPlayer(playerId: i32, controller: crate::Oculus::Haptics::Controller);
            inst fn ReleaseClip(clipId: i32) -> bool;
            inst fn ReleaseHapticPlayer(playerId: i32) -> bool;
            inst fn ResumeHapticPlayer(playerId: i32);
            inst fn SeekPlaybackPositionHapticPlayer(playerId: i32, _cordl_time: f32);
            inst fn SetAmplitudeHapticPlayer(playerId: i32, amplitude: f32);
            inst fn SetFrequencyShiftHapticPlayer(playerId: i32, amount: f32);
            inst fn SetHapticPlayerClip(playerId: i32, clipId: i32);
            inst fn SetPriorityHapticPlayer(playerId: i32, value: u32);
            inst fn StopHapticPlayer(playerId: i32);
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Oculus::Haptics::Haptics>;
            static fn get_IsPCMHaptics() -> bool;
            static fn set_IsPCMHaptics(value: bool);
        }
    }
}
