use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingUIController")]
cordl_type! {
    #[il2cpp("", "RecordingUIController", feature = "RecordingUIController")]
    class RecordingUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _circle: __il::Gc<crate::UnityEngine::GameObject>,
            pub _updateTimeSpan: f32,
            pub _initData: __il::Gc<crate::GlobalNamespace::RecordingUIController_InitData>,
            pub _lastUpdateTime: f32,
        }
        types {
            #[cfg(feature = "RecordingUIController+InitData")]
            pub InitData = crate::GlobalNamespace::RecordingUIController_InitData;
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RecordingUIController+InitData")]
cordl_type! {
    #[il2cpp("", "RecordingUIController/InitData", feature = "RecordingUIController+InitData")]
    class RecordingUIController_InitData: __il::Il2CppObject {
        fields {
            pub recordingEnabled: bool,
        }
        methods {
            ctor fn New(recordingEnabled: bool);
            inst fn _ctor(recordingEnabled: bool) = ".ctor";
        }
    }
}
