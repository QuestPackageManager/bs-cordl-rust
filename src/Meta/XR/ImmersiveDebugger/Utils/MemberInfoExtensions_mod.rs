use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+MemberInfoExtensions")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "MemberInfoExtensions", feature = "Meta+XR+ImmersiveDebugger+Utils+MemberInfoExtensions")]
    class MemberInfoExtensions: __il::Il2CppObject {
        methods {
            static fn BuildSignatureForDebugInspector(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn CanBeChanged(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn GetDataType(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            static fn GetValue(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn IsBaseTypeEqual(member: __il::Gc<crate::System::Reflection::MemberInfo>, _cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsCompatibleWithDebugInspector(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn IsPublic(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn IsStatic(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn IsTypeEqual(member: __il::Gc<crate::System::Reflection::MemberInfo>, _cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn SetValue(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instance: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
