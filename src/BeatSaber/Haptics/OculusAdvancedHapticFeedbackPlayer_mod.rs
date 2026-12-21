use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+OculusAdvancedHapticFeedbackPlayer")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "OculusAdvancedHapticFeedbackPlayer", feature = "BeatSaber+Haptics+OculusAdvancedHapticFeedbackPlayer")]
    class OculusAdvancedHapticFeedbackPlayer: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Haptics::IHapticFeedbackPlayer,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
            crate::Zenject::ITickable,
        }
        fields {
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _hapticPlayerStatesDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>, crate::UnityEngine::XR::XRNode>, __il::Gc<crate::BeatSaber::Haptics::OculusAdvancedHapticFeedbackPlayer_HapticPlayerState>>>,
            pub _hasAtLeastOneLoopingClipPlaying: bool,
            pub _isLeftHandSupported: crate::System::Nullable_1<bool>,
            pub _isRightHandSupported: crate::System::Nullable_1<bool>,
        }
        types {
            #[cfg(feature = "BeatSaber+Haptics+OculusAdvancedHapticFeedbackPlayer+HapticPlayerState")]
            pub HapticPlayerState = crate::BeatSaber::Haptics::OculusAdvancedHapticFeedbackPlayer_HapticPlayerState;
        }
        methods {
            inst fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            inst fn Dispose();
            static fn GetHapticClip(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>) -> __il::Gc<crate::Oculus::Haptics::HapticClip>;
            inst fn HandleApplicationQuitting();
            inst fn Initialize();
            static fn IsOculusTouchController(node: crate::UnityEngine::XR::XRNode) -> bool;
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>);
            inst fn Tick();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Haptics+OculusAdvancedHapticFeedbackPlayer+HapticPlayerState"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "OculusAdvancedHapticFeedbackPlayer/HapticPlayerState", feature = "BeatSaber+Haptics+OculusAdvancedHapticFeedbackPlayer+HapticPlayerState")]
    class OculusAdvancedHapticFeedbackPlayer_HapticPlayerState: __il::Il2CppObject {
        fields {
            pub player: __il::Gc<crate::Oculus::Haptics::HapticClipPlayer>,
            pub lastFrameTriggered: i32,
            pub isPlayingLoopingClip: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
