use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+IDebugUIPanel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "IDebugUIPanel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+IDebugUIPanel")]
    interface IDebugUIPanel, contract = IDebugUIPanel_Methods {
        methods {
            virtual(2) fn GetInspector(instance: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>;
            virtual(0) fn RegisterInspector(instance: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>;
            virtual(1) fn UnregisterInspector(instance: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, category: crate::Meta::XR::ImmersiveDebugger::Manager::Category, allCategories: bool);
        }
    }
}
