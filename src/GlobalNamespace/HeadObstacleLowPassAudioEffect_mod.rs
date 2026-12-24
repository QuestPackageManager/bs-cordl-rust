use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HeadObstacleLowPassAudioEffect")]
cordl_type! {
    #[il2cpp("", "HeadObstacleLowPassAudioEffect", feature = "HeadObstacleLowPassAudioEffect")]
    class HeadObstacleLowPassAudioEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _mainAudioEffects: __il::Gc<crate::GlobalNamespace::MainAudioEffects>,
            pub _headWasInObstacle: bool,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
