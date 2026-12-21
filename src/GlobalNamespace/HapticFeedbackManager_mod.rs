use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HapticFeedbackManager")]
cordl_type! {
    #[il2cpp("", "HapticFeedbackManager", feature = "HapticFeedbackManager")]
    class HapticFeedbackManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _rumbleHapticFeedbackPlayer: __il::Gc<crate::GlobalNamespace::RumbleHapticFeedbackPlayer>,
            pub _advancedHapticFeedbackPlayer: __il::Gc<crate::GlobalNamespace::IHapticFeedbackPlayer>,
            pub hapticFeedbackEnabled: bool,
        }
        methods {
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>);
            inst fn _ctor() = ".ctor";
        }
    }
}
