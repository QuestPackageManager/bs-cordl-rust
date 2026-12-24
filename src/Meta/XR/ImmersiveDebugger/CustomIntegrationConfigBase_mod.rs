use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+CustomIntegrationConfigBase")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "CustomIntegrationConfigBase", feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfigBase")]
    class CustomIntegrationConfigBase: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Meta::XR::ImmersiveDebugger::ICustomIntegrationConfig,
        }
        methods {
            inst fn Awake();
            virtual(5) fn GetCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
