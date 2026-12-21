use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+Manager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "Manager", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+Manager")]
    class Manager: crate::Meta::XR::ImmersiveDebugger::Manager::DebugManagerAddon_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Manager>> {
        fields {
            pub _sceneRegistry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::SceneRegistry>,
        }
        methods {
            ctor fn New();
            inst fn ProcessItem(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            inst fn Refresh();
            inst fn UnprocessItem(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Method() -> crate::Meta::XR::ImmersiveDebugger::Telemetry_Method;
        }
    }
}
