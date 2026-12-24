use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleDissolve")]
cordl_type! {
    #[il2cpp("", "ObstacleDissolve", feature = "ObstacleDissolve")]
    class ObstacleDissolve: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>,
            pub _cutoutAnimateEffect: __il::Gc<crate::GlobalNamespace::CutoutAnimateEffect>,
        }
        methods {
            inst fn Awake();
            inst fn HandleObcstacleDidStartDissolvingEvent(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, duration: f32);
            inst fn HandleObstacleDidInitEvent(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
