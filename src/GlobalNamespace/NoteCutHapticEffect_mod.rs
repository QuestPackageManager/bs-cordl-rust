use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutHapticEffect")]
cordl_type! {
    #[il2cpp("", "NoteCutHapticEffect", feature = "NoteCutHapticEffect")]
    class NoteCutHapticEffect: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _normalPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _chainHeadPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _chainLinkPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _bombPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _badCutPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _arcHeadPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _arcTailPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _arcHeadAndTailPreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _hapticFeedbackManager: __il::Gc<crate::GlobalNamespace::HapticFeedbackManager>,
        }
        types {
            #[cfg(feature = "NoteCutHapticEffect+Type")]
            pub Type = crate::GlobalNamespace::NoteCutHapticEffect_Type;
        }
        methods {
            inst fn HitNote(saberType: crate::GlobalNamespace::SaberType, _cordl_type: crate::GlobalNamespace::NoteCutHapticEffect_Type);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutHapticEffect+Type")]
cordl_type! {
    #[il2cpp("", "NoteCutHapticEffect/Type")]
    enum NoteCutHapticEffect_Type: i32 {
        ArcHead = 5i32,
        ArcHeadAndTail = 7i32,
        ArcTail = 6i32,
        BadCut = 4i32,
        Bomb = 3i32,
        ChainHead = 1i32,
        ChainLink = 2i32,
        Normal = 0i32,
    }
}
