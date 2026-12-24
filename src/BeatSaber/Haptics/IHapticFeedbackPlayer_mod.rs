use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+IHapticFeedbackPlayer")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "IHapticFeedbackPlayer", feature = "BeatSaber+Haptics+IHapticFeedbackPlayer")]
    interface IHapticFeedbackPlayer, contract = IHapticFeedbackPlayer_Methods {
        methods {
            virtual(1) fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            virtual(0) fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>);
        }
    }
}
