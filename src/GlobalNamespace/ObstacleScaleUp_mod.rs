use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleScaleUp")]
cordl_type! {
    #[il2cpp("", "ObstacleScaleUp", feature = "ObstacleScaleUp")]
    class ObstacleScaleUp: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fullScalePart: f32,
            pub _targetTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
        }
        methods {
            inst fn Awake();
            inst fn HandleObstacleControllerDidInit(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>);
            inst fn HandleObstacleControllerDidUpdateProgress(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>, _cordl_time: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn UpdateScale(progress: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
