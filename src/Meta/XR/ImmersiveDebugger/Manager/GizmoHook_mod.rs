use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+GizmoHook")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "GizmoHook", feature = "Meta+XR+ImmersiveDebugger+Manager+GizmoHook")]
    class GizmoHook: crate::Meta::XR::ImmersiveDebugger::Manager::Hook {
        fields {
            pub _SetState_k__BackingField: __il::Gc<crate::System::Action_1<bool>>,
            pub _GetState_k__BackingField: __il::Gc<crate::System::Func_1<bool>>,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, setState: __il::Gc<crate::System::Action_1<bool>>, getState: __il::Gc<crate::System::Func_1<bool>>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, setState: __il::Gc<crate::System::Action_1<bool>>, getState: __il::Gc<crate::System::Func_1<bool>>) = ".ctor";
            inst fn get_GetState() -> __il::Gc<crate::System::Func_1<bool>>;
            inst fn get_SetState() -> __il::Gc<crate::System::Action_1<bool>>;
        }
    }
}
