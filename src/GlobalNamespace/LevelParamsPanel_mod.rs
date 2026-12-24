use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelParamsPanel")]
cordl_type! {
    #[il2cpp("", "LevelParamsPanel", feature = "LevelParamsPanel")]
    class LevelParamsPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _notesPerSecondText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _notesCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _obstaclesCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _bombsCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_bombsCount(value: i32);
            inst fn set_notesCount(value: i32);
            inst fn set_notesPerSecond(value: f32);
            inst fn set_obstaclesCount(value: i32);
        }
    }
}
