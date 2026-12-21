use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidReflection")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidReflection", feature = "UnityEngine+AndroidReflection")]
    class AndroidReflection: __il::Il2CppObject {
        methods {
            static fn CreateInvocationError(ex: __il::Gc<crate::System::Exception>, methodNotFound: bool) -> crate::System::IntPtr;
            static fn GetConstructorMember(jclass: crate::System::IntPtr, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn GetFieldClass(field: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn GetFieldMember(jclass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr;
            static fn GetFieldSignature(field: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn GetMethodID(clazz: __il::Gc<__il::Il2CppString>, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn GetMethodMember(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr;
            static fn GetStaticMethodID(clazz: __il::Gc<__il::Il2CppString>, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn IsAssignableFrom(t: __il::Gc<crate::System::Type>, from: __il::Gc<crate::System::Type>) -> bool;
            static fn IsPrimitive(t: __il::Gc<crate::System::Type>) -> bool;
            static fn NewProxyInstance(player: crate::System::IntPtr, delegateHandle: crate::System::IntPtr, interfaze: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
