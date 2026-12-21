use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+_AndroidJNIHelper")]
cordl_type! {
    #[il2cpp("UnityEngine", "_AndroidJNIHelper", feature = "UnityEngine+_AndroidJNIHelper")]
    class _AndroidJNIHelper: __il::Il2CppObject {
        methods {
            static fn Box(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            static fn ConvertFromJNIArray<ArrayType>(array: crate::System::IntPtr) -> ArrayType;
            static fn ConvertToJNIArray(array: __il::Gc<crate::System::Array>) -> crate::System::IntPtr;
            static fn CreateJNIArgArray(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, ret: crate::System::Span_1<crate::UnityEngine::jvalue>);
            static fn CreateJavaProxy(player: crate::System::IntPtr, delegateHandle: crate::System::IntPtr, proxy: __il::Gc<crate::UnityEngine::AndroidJavaProxy>) -> crate::System::IntPtr;
            static fn CreateJavaRunnable(jrunnable: __il::Gc<crate::UnityEngine::AndroidJavaRunnable>) -> crate::System::IntPtr;
            static fn DeleteJNIArgArray(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, jniArgs: crate::System::Span_1<crate::UnityEngine::jvalue>);
            static fn GetConstructorID_Il2CppArray0(jclass: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> crate::System::IntPtr = "GetConstructorID";
            static fn GetConstructorID_Il2CppString1(jclass: crate::System::IntPtr, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetConstructorID";
            static fn GetFieldID_Il2CppString__cordl_bool1(jclass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetFieldID";
            static fn GetFieldID__cordl_bool0<ReturnType>(jclass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetFieldID";
            static fn GetMethodIDFallback(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr;
            static fn GetMethodID_Il2CppArray0(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_Il2CppArray1<ReturnType>(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_Il2CppString2(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetSignature_Il2CppArray1(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn GetSignature_Il2CppArray2<ReturnType>(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn GetSignature_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn InvokeJavaProxyMethod(proxy: __il::Gc<crate::UnityEngine::AndroidJavaProxy>, jmethodName: crate::System::IntPtr, jargs: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            static fn Unbox(obj: __il::Gc<crate::UnityEngine::AndroidJavaObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn UnboxArray(obj: __il::Gc<crate::UnityEngine::AndroidJavaObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
