use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+ICustomIntegrationConfig")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "ICustomIntegrationConfig", feature = "Meta+XR+ImmersiveDebugger+ICustomIntegrationConfig")]
    interface ICustomIntegrationConfig, contract = ICustomIntegrationConfig_Methods {
        methods {
            virtual(0) fn GetCamera() -> __il::Gc<crate::UnityEngine::Camera>;
        }
    }
}
