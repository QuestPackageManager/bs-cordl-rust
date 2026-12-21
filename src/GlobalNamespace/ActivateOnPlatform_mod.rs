use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ActivateOnPlatform")]
cordl_type! {
    #[il2cpp("", "ActivateOnPlatform", feature = "ActivateOnPlatform")]
    class ActivateOnPlatform: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _vrPlatformSdk: crate::GlobalNamespace::VRPlatformSDK,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
