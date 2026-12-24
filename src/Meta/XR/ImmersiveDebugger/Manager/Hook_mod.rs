use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Hook")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Hook", feature = "Meta+XR+ImmersiveDebugger+Manager+Hook")]
    class Hook: __il::Il2CppObject, contract = Hook_Methods {
        fields {
            pub _instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle,
            pub _attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>,
            pub _memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub _instance: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Matches(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instance: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> bool;
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            inst fn get_Attribute() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>;
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_Valid() -> bool;
        }
    }
}
