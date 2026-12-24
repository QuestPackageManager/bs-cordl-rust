use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+ColocationController")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "ColocationController", feature = "Meta+XR+MultiplayerBlocks+Shared+ColocationController")]
    class ColocationController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub ColocationReadyCallbacks: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub DebuggingOptions: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::ColocationDebuggingOptions>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
