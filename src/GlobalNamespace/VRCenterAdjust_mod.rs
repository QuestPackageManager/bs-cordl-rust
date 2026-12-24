use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRCenterAdjust")]
cordl_type! {
    #[il2cpp("", "VRCenterAdjust", feature = "VRCenterAdjust")]
    class VRCenterAdjust: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResetRoom();
            inst fn SetRoomTransformOffset();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
