use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+ExampleCustomIntegrationConfig")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "ExampleCustomIntegrationConfig", feature = "Meta+XR+ImmersiveDebugger+ExampleCustomIntegrationConfig")]
    class ExampleCustomIntegrationConfig: crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfigBase, marker = UnityObject {
        methods {
            virtual(5) fn GetCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
