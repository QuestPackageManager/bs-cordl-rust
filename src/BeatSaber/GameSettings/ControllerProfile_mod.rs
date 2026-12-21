use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfile")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfile", feature = "BeatSaber+GameSettings+ControllerProfile")]
    class ControllerProfile: __il::Il2CppObject {
        fields {
            pub localizationKey: __il::Gc<__il::Il2CppString>,
            pub index: i32,
            pub modifiable: bool,
            pub _alternativeHandling_k__BackingField: bool,
            pub _leftController_k__BackingField: crate::BeatSaber::GameSettings::Controller,
            pub _rightController_k__BackingField: crate::BeatSaber::GameSettings::Controller,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
        }
        methods {
            inst fn Activate(xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>);
            inst fn ApplyFromSaveData(saveData: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>);
            inst fn CopyFromLeftToRight();
            inst fn CopyFromOtherControllerProfile(other: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>);
            inst fn CopyFromRightToLeft();
            inst fn Deactivate();
            static fn FromSaveData(controllerProfileSaveData: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>, index: i32) -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
            inst fn HasDefaultValues() -> bool;
            ctor fn New(localizationKey: __il::Gc<__il::Il2CppString>, index: i32, modifiable: bool, alternativeHandling: bool, leftController: crate::BeatSaber::GameSettings::Controller, rightController: crate::BeatSaber::GameSettings::Controller);
            inst fn RefreshControllers();
            inst fn SetRotateThanMove(value: bool);
            inst fn ToSaveData() -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>;
            inst fn UpdateControllerOffset(isLeft: bool, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Vector3);
            inst fn UpdateControllerPosition(isLeft: bool, value: crate::UnityEngine::Vector3);
            inst fn UpdateControllerRotation(isLeft: bool, value: crate::UnityEngine::Vector3);
            inst fn _ctor(localizationKey: __il::Gc<__il::Il2CppString>, index: i32, modifiable: bool, alternativeHandling: bool, leftController: crate::BeatSaber::GameSettings::Controller, rightController: crate::BeatSaber::GameSettings::Controller) = ".ctor";
            inst fn get_alternativeHandling() -> bool;
            inst fn get_leftController() -> crate::BeatSaber::GameSettings::Controller;
            inst fn get_rightController() -> crate::BeatSaber::GameSettings::Controller;
            inst fn set_alternativeHandling(value: bool);
            inst fn set_leftController(value: crate::BeatSaber::GameSettings::Controller);
            inst fn set_rightController(value: crate::BeatSaber::GameSettings::Controller);
        }
    }
}
