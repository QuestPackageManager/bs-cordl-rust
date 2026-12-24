use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+IDebugManager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "IDebugManager", feature = "Meta+XR+ImmersiveDebugger+Manager+IDebugManager")]
    interface IDebugManager, contract = IDebugManager_Methods {
        methods {
            virtual(5) fn GetCountPerType(_cordl_type: __il::Gc<crate::System::Type>) -> i32;
            virtual(1) fn ProcessType(_cordl_type: __il::Gc<crate::System::Type>);
            virtual(3) fn ProcessTypeFromHierarchy(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            virtual(2) fn ProcessTypeFromInspector(_cordl_type: __il::Gc<crate::System::Type>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            virtual(0) fn Setup(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>);
            virtual(4) fn get_TelemetryAnnotation() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
