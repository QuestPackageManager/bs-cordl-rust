use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+GizmoManagerForAddon")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "GizmoManagerForAddon", feature = "Meta+XR+ImmersiveDebugger+Manager+GizmoManagerForAddon")]
    class GizmoManagerForAddon: crate::Meta::XR::ImmersiveDebugger::Manager::SubManagerForAddon {
        fields {
            pub _memberToGizmoRendererManagerDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Reflection::MemberInfo>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::Gizmo::GizmoRendererManager>>>,
        }
        methods {
            ctor fn New();
            virtual(10) fn RegisterSpecialisedWidget(member: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_TelemetryAnnotation() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
