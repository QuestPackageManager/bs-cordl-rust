use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SharedSpatialAnchorErrorHandler")]
cordl_type! {
    #[il2cpp("", "SharedSpatialAnchorErrorHandler", feature = "SharedSpatialAnchorErrorHandler")]
    class SharedSpatialAnchorErrorHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub DisableRuntimeGUIAlerts: bool,
            pub AlertViewHUDPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub cloudPermissionMsg: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Awake();
            inst fn LogWarning(msg: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnAnchorCreate(_cordl__: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn OnAnchorErase(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn OnAnchorEraseAll(result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn OnAnchorShare(_cordl__: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn OnSharedSpatialAnchorLoad(loadedAnchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn _ctor() = ".ctor";
        }
    }
}
