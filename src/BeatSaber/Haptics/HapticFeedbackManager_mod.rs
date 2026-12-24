use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+HapticFeedbackManager")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "HapticFeedbackManager", feature = "BeatSaber+Haptics+HapticFeedbackManager")]
    class HapticFeedbackManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rumbleHapticFeedbackPlayer: __il::Gc<crate::BeatSaber::Haptics::RumbleHapticFeedbackPlayer>,
            pub _advancedHapticFeedbackPlayer: __il::Gc<crate::BeatSaber::Haptics::IHapticFeedbackPlayer>,
            pub hapticFeedbackEnabled: bool,
        }
        methods {
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>);
            inst fn _ctor() = ".ctor";
        }
    }
}
