use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeactivateVRControllersOnFocusCapture")]
cordl_type! {
    #[il2cpp("", "DeactivateVRControllersOnFocusCapture", feature = "DeactivateVRControllersOnFocusCapture")]
    class DeactivateVRControllersOnFocusCapture: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IVerboseLogger,
        }
        fields {
            pub _vrControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::VRController>>>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _vrControllerGameObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
        }
        methods {
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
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
