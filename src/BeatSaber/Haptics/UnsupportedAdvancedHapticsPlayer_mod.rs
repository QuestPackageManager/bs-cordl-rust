use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+UnsupportedAdvancedHapticsPlayer")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "UnsupportedAdvancedHapticsPlayer", feature = "BeatSaber+Haptics+UnsupportedAdvancedHapticsPlayer")]
    class UnsupportedAdvancedHapticsPlayer: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Haptics::IHapticFeedbackPlayer,
        }
        methods {
            inst fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>);
            inst fn _ctor() = ".ctor";
        }
    }
}
