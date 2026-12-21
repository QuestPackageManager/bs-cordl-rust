use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfileSaveData")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfileSaveData", feature = "BeatSaber+GameSettings+ControllerProfileSaveData")]
    class ControllerProfileSaveData: __il::Il2CppObject {
        fields {
            pub alternativeHandling: bool,
            pub leftController: crate::BeatSaber::GameSettings::Controller,
            pub rightController: crate::BeatSaber::GameSettings::Controller,
        }
        methods {
            ctor fn New(alternativeHandling: bool, leftController: crate::BeatSaber::GameSettings::Controller, rightController: crate::BeatSaber::GameSettings::Controller);
            inst fn _ctor(alternativeHandling: bool, leftController: crate::BeatSaber::GameSettings::Controller, rightController: crate::BeatSaber::GameSettings::Controller) = ".ctor";
        }
    }
}
