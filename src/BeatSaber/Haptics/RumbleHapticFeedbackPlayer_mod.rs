use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+RumbleHapticFeedbackPlayer")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "RumbleHapticFeedbackPlayer", feature = "BeatSaber+Haptics+RumbleHapticFeedbackPlayer")]
    class RumbleHapticFeedbackPlayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _rumblesByNode: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::XR::XRNode, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::BeatSaber::Haptics::RumbleData>>>>>,
        }
        consts {
            kContinuousRumbleFrameDuration: f32 = 0.016666668f32;
        }
        methods {
            inst fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            inst fn GetRumble(node: crate::UnityEngine::XR::XRNode, preset: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::BeatSaber::Haptics::RumbleData>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>);
            inst fn UpdateRumbles();
            inst fn _ctor() = ".ctor";
        }
    }
}
