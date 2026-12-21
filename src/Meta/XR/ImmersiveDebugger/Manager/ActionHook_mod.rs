use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+ActionHook")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "ActionHook", feature = "Meta+XR+ImmersiveDebugger+Manager+ActionHook")]
    class ActionHook: crate::Meta::XR::ImmersiveDebugger::Manager::Hook {
        fields {
            pub _Delegate_k__BackingField: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            inst fn get_Delegate() -> __il::Gc<crate::System::Action>;
            inst fn set_Delegate(value: __il::Gc<crate::System::Action>);
        }
    }
}
