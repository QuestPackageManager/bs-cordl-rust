use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaProxy")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaProxy", feature = "UnityEngine+AndroidJavaProxy")]
    class AndroidJavaProxy: __il::Il2CppObject {
        fields {
            pub javaInterface: __il::Gc<crate::UnityEngine::AndroidJavaClass>,
            pub proxyObject: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn GetProxyObject() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            inst fn GetRawProxy() -> crate::System::IntPtr;
            virtual(4) fn Invoke_Il2CppArray0(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::UnityEngine::AndroidJavaObject> = "Invoke";
            virtual(5) fn Invoke_Il2CppArray1(methodName: __il::Gc<__il::Il2CppString>, javaArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaObject>>>) -> __il::Gc<crate::UnityEngine::AndroidJavaObject> = "Invoke";
            virtual(6) fn Invoke_IntPtr2(methodName: __il::Gc<__il::Il2CppString>, javaArgs: crate::System::IntPtr) -> crate::System::IntPtr = "Invoke";
            ctor fn New_AndroidJavaClass1(javaInterface: __il::Gc<crate::UnityEngine::AndroidJavaClass>);
            ctor fn New_Il2CppString0(javaInterface: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_AndroidJavaClass1(javaInterface: __il::Gc<crate::UnityEngine::AndroidJavaClass>) = ".ctor";
            inst fn _ctor_Il2CppString0(javaInterface: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn equals(obj: __il::Gc<crate::UnityEngine::AndroidJavaObject>) -> bool;
            virtual(8) fn hashCode() -> i32;
            virtual(9) fn toString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
