use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionStage")]
cordl_type! {
    #[il2cpp("", "MissionStage", feature = "MissionStage")]
    class MissionStage: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _minimumMissionsToUnlock: i32,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_minimumMissionsToUnlock() -> i32;
            inst fn get_position() -> crate::UnityEngine::Vector2;
        }
    }
}
