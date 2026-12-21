use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Tweak_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Tweak`1", feature = "Meta+XR+ImmersiveDebugger+Manager+Tweak_1")]
    class Tweak_1<T>: crate::Meta::XR::ImmersiveDebugger::Manager::Tweak {
        fields {
            pub _getter: __il::Gc<crate::System::Func_1<T>>,
            pub _setter: __il::Gc<crate::System::Action_1<T>>,
            pub _min: T,
            pub _max: T,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            virtual(4) fn get_Tween() -> f32;
            virtual(5) fn set_Tween(value: f32);
        }
    }
}
