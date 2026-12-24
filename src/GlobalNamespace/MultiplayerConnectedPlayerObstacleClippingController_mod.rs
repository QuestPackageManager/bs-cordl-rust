use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerObstacleClippingController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerObstacleClippingController", feature = "MultiplayerConnectedPlayerObstacleClippingController")]
    class MultiplayerConnectedPlayerObstacleClippingController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
        }
        methods {
            ctor fn New();
            inst fn SetClippingParams(position: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
