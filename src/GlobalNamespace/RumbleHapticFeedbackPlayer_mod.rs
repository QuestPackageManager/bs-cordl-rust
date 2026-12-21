use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RumbleHapticFeedbackPlayer")]
cordl_type! {
    #[il2cpp("", "RumbleHapticFeedbackPlayer", feature = "RumbleHapticFeedbackPlayer")]
    class RumbleHapticFeedbackPlayer: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::IHapticFeedbackPlayer,
        }
        fields {
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _rumblesByNode: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::XR::XRNode, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::GlobalNamespace::RumbleHapticFeedbackPlayer_RumbleData>>>>>,
        }
        consts {
            kContinuousRumbleFrameDuration: f32 = 0.016666668f32;
        }
        types {
            #[cfg(feature = "RumbleHapticFeedbackPlayer+RumbleData")]
            pub RumbleData = crate::GlobalNamespace::RumbleHapticFeedbackPlayer_RumbleData;
        }
        methods {
            inst fn CanPlayHapticPreset(hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>, node: crate::UnityEngine::XR::XRNode) -> bool;
            inst fn GetRumble(node: crate::UnityEngine::XR::XRNode, preset: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::GlobalNamespace::RumbleHapticFeedbackPlayer_RumbleData>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn PlayHapticFeedback(node: crate::UnityEngine::XR::XRNode, hapticPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>);
            inst fn UpdateRumbles();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RumbleHapticFeedbackPlayer+RumbleData")]
cordl_type! {
    #[il2cpp("", "RumbleHapticFeedbackPlayer/RumbleData", feature = "RumbleHapticFeedbackPlayer+RumbleData")]
    class RumbleHapticFeedbackPlayer_RumbleData: __il::Il2CppObject {
        fields {
            pub active: bool,
            pub continuous: bool,
            pub strength: f32,
            pub endTime: f32,
            pub frequency: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
