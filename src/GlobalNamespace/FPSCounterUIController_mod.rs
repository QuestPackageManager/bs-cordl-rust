use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FPSCounterUIController")]
cordl_type! {
    #[il2cpp("", "FPSCounterUIController", feature = "FPSCounterUIController")]
    class FPSCounterUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _uiUpdateTimeInterval: f32,
            pub _currentFPSText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _lowestFPSText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _highestFPSText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _droppedFramesText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _fpsCounter: __il::Gc<crate::GlobalNamespace::FPSCounter>,
            pub _timeToUpdateUI: f32,
        }
        methods {
            inst fn Awake();
            inst fn LateUpdate();
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
