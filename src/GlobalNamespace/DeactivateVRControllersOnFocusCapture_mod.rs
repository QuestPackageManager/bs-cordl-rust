use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeactivateVRControllersOnFocusCapture")]
cordl_type! {
    #[il2cpp("", "DeactivateVRControllersOnFocusCapture", feature = "DeactivateVRControllersOnFocusCapture")]
    class DeactivateVRControllersOnFocusCapture: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::IVerboseLogger,
        }
        fields {
            pub _vrControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::VRController>>>,
            pub _vrControllerGameObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn UpdateVRControllerActiveState();
            inst fn _ctor() = ".ctor";
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
