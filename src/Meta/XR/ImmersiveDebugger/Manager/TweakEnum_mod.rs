use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+TweakEnum")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "TweakEnum", feature = "Meta+XR+ImmersiveDebugger+Manager+TweakEnum")]
    class TweakEnum: crate::Meta::XR::ImmersiveDebugger::Manager::Tweak {
        fields {
            pub _enumType: __il::Gc<crate::System::Type>,
            pub _Tween_k__BackingField: f32,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, enumType: __il::Gc<crate::System::Type>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, enumType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Member() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            virtual(4) fn get_Tween() -> f32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn set_Tween(value: f32);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
