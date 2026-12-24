use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+SubManagerForAddon")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "SubManagerForAddon", feature = "Meta+XR+ImmersiveDebugger+Manager+SubManagerForAddon")]
    class SubManagerForAddon: __il::Il2CppObject, contract = SubManagerForAddon_Methods {
        implements {
            crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MemberInfo>>>>>,
            pub _uiPanel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>,
            pub InstanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
        }
        methods {
            inst fn GetCountPerType(_cordl_type: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New();
            inst fn ProcessType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn ProcessTypeFromHierarchy(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn ProcessTypeFromInspector(_cordl_type: __il::Gc<crate::System::Type>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            abstract(10) fn RegisterSpecialisedWidget(member: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> bool;
            inst fn Setup(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>);
            inst fn _ctor() = ".ctor";
            abstract(11) fn get_TelemetryAnnotation() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
