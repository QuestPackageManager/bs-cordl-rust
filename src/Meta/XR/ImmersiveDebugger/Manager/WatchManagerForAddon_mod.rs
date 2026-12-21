use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+WatchManagerForAddon")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "WatchManagerForAddon", feature = "Meta+XR+ImmersiveDebugger+Manager+WatchManagerForAddon")]
    class WatchManagerForAddon: crate::Meta::XR::ImmersiveDebugger::Manager::SubManagerForAddon {
        methods {
            ctor fn New();
            virtual(10) fn RegisterSpecialisedWidget(member: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_TelemetryAnnotation() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
