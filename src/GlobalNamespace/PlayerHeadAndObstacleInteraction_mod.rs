use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerHeadAndObstacleInteraction")]
cordl_type! {
    #[il2cpp("", "PlayerHeadAndObstacleInteraction", feature = "PlayerHeadAndObstacleInteraction")]
    class PlayerHeadAndObstacleInteraction: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub headDidEnterObstaclesEvent: __il::Gc<crate::System::Action>,
            pub headDidEnterObstacleEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub headDidLeaveObstacleEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub _lastFrameNumCheck: i32,
            pub _intersectingObstacles: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub _prevFrameNumberOfIntersectingObstaclesCount: i32,
        }
        methods {
            ctor fn New();
            inst fn RefreshIntersectingObstacles(worldPos: crate::UnityEngine::Vector3);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_headDidEnterObstacleEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_headDidEnterObstaclesEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_headDidLeaveObstacleEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn get_playerHeadIsInObstacle() -> bool;
            inst fn remove_headDidEnterObstacleEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_headDidEnterObstaclesEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_headDidLeaveObstacleEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
        }
    }
}
