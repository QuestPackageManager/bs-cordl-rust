use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+WatchUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "WatchUtils", feature = "Meta+XR+ImmersiveDebugger+Manager+WatchUtils")]
    class WatchUtils: __il::Il2CppObject {
        consts {
            MaxLetterCount: i32 = 64i32;
        }
        methods {
            static fn Create(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>;
            static fn FormatFloat(value: f32) -> __il::Gc<__il::Il2CppString>;
            static fn RegisterTexture(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn Register_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "Register";
            static fn Register_Watch_1_ToDisplayStringSignature_i32_0<T>(toDisplayString: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch_1_ToDisplayStringSignature<T>>, numberOfValues: i32) -> __il::Gc<crate::System::Type> = "Register";
        }
    }
}
