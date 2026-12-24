use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredObstacleController")]
cordl_type! {
    #[il2cpp("", "MirroredObstacleController", feature = "MirroredObstacleController")]
    class MirroredObstacleController: crate::GlobalNamespace::ObstacleControllerBase, marker = UnityObject {
        fields {
            pub _stretchableObstacle: __il::Gc<crate::GlobalNamespace::StretchableObstacle>,
            pub _followedObstacle: __il::Gc<crate::GlobalNamespace::ObstacleController>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _followedTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        types {
            #[cfg(feature = "MirroredObstacleController+Pool")]
            pub Pool = crate::GlobalNamespace::MirroredObstacleController_Pool;
        }
        methods {
            inst fn Awake();
            inst fn HandleDidStartDissolving(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, duration: f32);
            inst fn Mirror(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveListeners();
            inst fn Update();
            inst fn UpdatePositionAndRotation();
            inst fn _ctor() = ".ctor";
            inst fn set_hide(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_MirroredObstacleController+Pool")]
cordl_type! {
    #[il2cpp("", "MirroredObstacleController/Pool", feature = "MirroredObstacleController+Pool")]
    class MirroredObstacleController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MirroredObstacleController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
