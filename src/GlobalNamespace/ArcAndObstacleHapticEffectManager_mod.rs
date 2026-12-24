use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ArcAndObstacleHapticEffectManager")]
cordl_type! {
    #[il2cpp("", "ArcAndObstacleHapticEffectManager", feature = "ArcAndObstacleHapticEffectManager")]
    class ArcAndObstacleHapticEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _obstacleSaberSparkleEffectManager: __il::Gc<crate::GlobalNamespace::ObstacleSaberSparkleEffectManager>,
            pub _sliderInteractionManagers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _leftHandEffectState: __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState>,
            pub _rightHandEffectState: __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState>,
        }
        types {
            #[cfg(feature = "ArcAndObstacleHapticEffectManager+EffectState")]
            pub EffectState = crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState;
        }
        methods {
            inst fn GetState_ColorType1(colorType: crate::GlobalNamespace::ColorType) -> __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState> = "GetState";
            inst fn GetState_SaberType0(saberType: crate::GlobalNamespace::SaberType) -> __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState> = "GetState";
            inst fn HandleSliderInteractionManagerAllSliderWereRemovedFromActiveSliders(sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>);
            inst fn HandleSliderInteractionManagerSliderWasAddedToActiveSliders(sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>, sliderInteractionParam: f32);
            inst fn HandleSparkleEffectDidEnd(saberType: crate::GlobalNamespace::SaberType);
            inst fn HandleSparkleEffectDidStart(saberType: crate::GlobalNamespace::SaberType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn TryDisableThis();
            inst fn Update();
            inst fn UpdateHaptic(state: __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager_EffectState>, node: crate::UnityEngine::XR::XRNode);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ArcAndObstacleHapticEffectManager+EffectState")]
cordl_type! {
    #[il2cpp("", "ArcAndObstacleHapticEffectManager/EffectState", feature = "ArcAndObstacleHapticEffectManager+EffectState")]
    class ArcAndObstacleHapticEffectManager_EffectState: __il::Il2CppObject {
        fields {
            pub colorType: crate::GlobalNamespace::ColorType,
            pub sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>,
            pub isInTheObstacle: bool,
            pub isSliderActive: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_canBeActive() -> bool;
            inst fn get_isActive() -> bool;
        }
    }
}
