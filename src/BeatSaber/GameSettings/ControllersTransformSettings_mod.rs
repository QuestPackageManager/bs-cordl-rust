use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllersTransformSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllersTransformSettings", feature = "BeatSaber+GameSettings+ControllersTransformSettings")]
    class ControllersTransformSettings: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _isLeft: bool,
            pub _posXSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _posYSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _posZSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _rotXSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _rotYSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _rotZSlider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _selectedControllerProfile: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>,
        }
        consts {
            kPositionMul: f32 = 100f32;
            kPositionStep: f32 = 0.1f32;
            kRotationStep: f32 = 1f32;
        }
        methods {
            inst fn Deactivate();
            inst fn HandlePositionSliderValueDidChange(slider: __il::Gc<crate::HMUI::RangeValuesTextSlider>, value: f32);
            inst fn HandleRotationSliderValueDidChange(slider: __il::Gc<crate::HMUI::RangeValuesTextSlider>, value: f32);
            inst fn Initialize();
            ctor fn New();
            inst fn RefreshView(controllerProfile: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>);
            inst fn SetInteractable(interactable: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_selectedControllerProfile() -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
        }
    }
}
