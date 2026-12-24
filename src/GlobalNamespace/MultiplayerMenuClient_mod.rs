use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerMenuClient")]
cordl_type! {
    #[il2cpp("", "MultiplayerMenuClient", feature = "MultiplayerMenuClient")]
    class MultiplayerMenuClient: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _menuPlayerController: __il::Gc<crate::GlobalNamespace::MenuPlayerController>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
