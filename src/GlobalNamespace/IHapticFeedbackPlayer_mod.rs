use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IHapticFeedbackPlayer")]
cordl_type! {
    #[il2cpp("", "IHapticFeedbackPlayer", feature = "IHapticFeedbackPlayer")]
    interface IHapticFeedbackPlayer {
        methods {
            virtual(1) fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            virtual(0) fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>);
        }
    }
}
