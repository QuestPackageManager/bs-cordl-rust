use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerObstacleController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerObstacleController", feature = "MultiplayerConnectedPlayerObstacleController")]
    class MultiplayerConnectedPlayerObstacleController: crate::GlobalNamespace::ObstacleController, marker = UnityObject {
        fields {
            pub _multiplayerConnectedPlayerObstacleClippingController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleClippingController>,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerObstacleController+Pool")]
            pub Pool = crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController_Pool;
        }
        methods {
            virtual(7) fn Init(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerObstacleController+Pool")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerObstacleController/Pool", feature = "MultiplayerConnectedPlayerObstacleController+Pool")]
    class MultiplayerConnectedPlayerObstacleController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController>> {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            ctor fn New();
            virtual(18) fn OnCreated(item: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController>);
            inst fn _ctor() = ".ctor";
        }
    }
}
