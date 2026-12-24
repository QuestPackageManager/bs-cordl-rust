use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RoomAdjustSettingsViewController")]
cordl_type! {
    #[il2cpp("", "RoomAdjustSettingsViewController", feature = "RoomAdjustSettingsViewController")]
    class RoomAdjustSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _xStepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
            pub _yStepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
            pub _zStepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
            pub _rotStepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
            pub _resetButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
        }
        consts {
            kHorizontalMoveStep: f32 = 0.1f32;
            kRotationStep: f32 = 5f32;
            kVerticalMoveStep: f32 = 0.05f32;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn Move(_cordl_move: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn RefreshRoomOffsetValuePicker(stepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>, value: f32);
            inst fn RefreshTexts();
            inst fn ResetRoom();
            inst fn Rotate(rotation: f32);
            inst fn _DidActivate_b__10_0() = "<DidActivate>b__10_0";
            inst fn _DidActivate_b__10_1() = "<DidActivate>b__10_1";
            inst fn _DidActivate_b__10_2() = "<DidActivate>b__10_2";
            inst fn _DidActivate_b__10_3() = "<DidActivate>b__10_3";
            inst fn _DidActivate_b__10_4() = "<DidActivate>b__10_4";
            inst fn _DidActivate_b__10_5() = "<DidActivate>b__10_5";
            inst fn _DidActivate_b__10_6() = "<DidActivate>b__10_6";
            inst fn _DidActivate_b__10_7() = "<DidActivate>b__10_7";
            inst fn _DidActivate_b__10_8() = "<DidActivate>b__10_8";
            inst fn _ctor() = ".ctor";
        }
    }
}
