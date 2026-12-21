use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleSpawnData")]
cordl_type! {
    #[il2cpp("", "ObstacleSpawnData", feature = "ObstacleSpawnData")]
    struct ObstacleSpawnData {
        fields {
            pub moveOffset: crate::UnityEngine::Vector3,
            pub obstacleWidth: f32,
            pub obstacleHeight: f32,
        }
        methods {
            inst fn _ctor(moveOffset: crate::UnityEngine::Vector3, obstacleWidth: f32, obstacleHeight: f32) = ".ctor";
        }
    }
}
