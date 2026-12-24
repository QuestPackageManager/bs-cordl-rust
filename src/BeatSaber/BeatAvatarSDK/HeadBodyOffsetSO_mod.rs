use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+HeadBodyOffsetSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "HeadBodyOffsetSO", feature = "BeatSaber+BeatAvatarSDK+HeadBodyOffsetSO")]
    class HeadBodyOffsetSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _headNeckOffset: crate::UnityEngine::Vector3,
            pub _verticalOffset: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_headNeckOffset() -> crate::UnityEngine::Vector3;
            inst fn get_verticalOffset() -> f32;
        }
    }
}
