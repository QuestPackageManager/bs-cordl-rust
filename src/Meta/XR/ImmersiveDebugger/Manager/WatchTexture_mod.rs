use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+WatchTexture")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "WatchTexture", feature = "Meta+XR+ImmersiveDebugger+Manager+WatchTexture")]
    class WatchTexture: crate::Meta::XR::ImmersiveDebugger::Manager::Watch {
        fields {
            pub _getter: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Texture2D>>>,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            virtual(6) fn get_NumberOfValues() -> i32;
            inst fn get_Texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            virtual(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_Values() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
