use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Tweak")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Tweak", feature = "Meta+XR+ImmersiveDebugger+Manager+Tweak")]
    class Tweak: crate::Meta::XR::ImmersiveDebugger::Manager::Hook {
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            virtual(4) fn get_Tween() -> f32;
            virtual(5) fn set_Tween(value: f32);
        }
    }
}
