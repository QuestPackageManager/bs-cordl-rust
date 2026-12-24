use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerResultsController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerResultsController", feature = "MultiplayerLocalInactivePlayerResultsController")]
    class MultiplayerLocalInactivePlayerResultsController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
        }
        methods {
            inst fn HandleMultiplayerStateChange(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetMultiplayerState(state: crate::GlobalNamespace::MultiplayerController_State);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
