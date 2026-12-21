use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnsupportedAdvancedHapticsPlayer")]
cordl_type! {
    #[il2cpp("", "UnsupportedAdvancedHapticsPlayer", feature = "UnsupportedAdvancedHapticsPlayer")]
    class UnsupportedAdvancedHapticsPlayer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IHapticFeedbackPlayer,
        }
        methods {
            inst fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>);
            inst fn _ctor() = ".ctor";
        }
    }
}
