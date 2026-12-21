use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRControllersValueSettingsOffsets")]
cordl_type! {
    #[il2cpp("", "VRControllersValueSettingsOffsets", feature = "VRControllersValueSettingsOffsets")]
    class VRControllersValueSettingsOffsets: crate::GlobalNamespace::VRControllerTransformOffset {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _controllersProfile: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesModel>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_alternativeHandling() -> bool;
            virtual(5) fn get_leftPositionOffset() -> crate::UnityEngine::Vector3;
            virtual(6) fn get_leftRotationOffset() -> crate::UnityEngine::Vector3;
            virtual(7) fn get_rightPositionOffset() -> crate::UnityEngine::Vector3;
            virtual(8) fn get_rightRotationOffset() -> crate::UnityEngine::Vector3;
        }
    }
}
