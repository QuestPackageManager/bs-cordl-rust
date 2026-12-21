use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+TweakUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "TweakUtils", feature = "Meta+XR+ImmersiveDebugger+Manager+TweakUtils")]
    class TweakUtils: __il::Il2CppObject {
        consts {
            Max: &'static str = "max";
            Min: &'static str = "min";
        }
        methods {
            static fn Create_MemberInfo_DebugMember_InstanceHandle0(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak> = "Create";
            static fn Create_Type1(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::TweakEnum> = "Create";
            static fn IsMemberValidForTweak(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn IsTypeSupported(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsTypeSupportsValueRange(t: __il::Gc<crate::System::Type>) -> bool;
            static fn ProcessMinMaxRange(member: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, instance: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            static fn Register<T>(inverseLerp: __il::Gc<crate::System::Func_4<T, T, T, f32>>, lerp: __il::Gc<crate::System::Func_4<T, T, f32, T>>, fromFloat: __il::Gc<crate::System::Func_2<f32, T>>);
            static fn RoundToNearest(value: f32, op: __il::Gc<__il::Il2CppString>) -> f32;
        }
    }
}
