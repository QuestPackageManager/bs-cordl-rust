use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactiveClient")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactiveClient", feature = "MultiplayerLocalInactiveClient")]
    class MultiplayerLocalInactiveClient: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
