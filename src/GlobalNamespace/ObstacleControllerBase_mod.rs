use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleControllerBase")]
cordl_type! {
    #[il2cpp("", "ObstacleControllerBase", feature = "ObstacleControllerBase")]
    class ObstacleControllerBase: crate::UnityEngine::MonoBehaviour, contract = ObstacleControllerBase_Methods, marker = UnityObject {
        fields {
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub didInitEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>>>,
            pub didStartDissolvingEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, f32>>,
        }
        consts {
            kObstacleWidthZFightGapScale: f32 = 0.98f32;
        }
        methods {
            inst fn InvokeDidInitEvent(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>);
            inst fn InvokeDidStartDissolvingEvent(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, duration: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>>>);
            inst fn add_didStartDissolvingEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, f32>>);
            inst fn remove_didInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>>>);
            inst fn remove_didStartDissolvingEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleControllerBase>, f32>>);
        }
    }
}
