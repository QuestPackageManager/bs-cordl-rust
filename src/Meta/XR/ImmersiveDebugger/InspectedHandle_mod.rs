use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+InspectedHandle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "InspectedHandle", feature = "Meta+XR+ImmersiveDebugger+InspectedHandle")]
    class InspectedHandle: crate::Meta::XR::ImmersiveDebugger::InspectedItemBase {
        fields {
            pub inspectedMembers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedMember>>>,
            pub _InstanceHandle_k__BackingField: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle,
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Initialize(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            ctor fn New(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn TryGetMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, inspectedMember: __il::ByRefMut<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedMember>>) -> bool;
            inst fn _ctor(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_InstanceHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn set_InstanceHandle(value: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            inst fn set_Type(value: __il::Gc<crate::System::Type>);
        }
    }
}
