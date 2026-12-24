use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJNIHelper")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJNIHelper", feature = "UnityEngine+AndroidJNIHelper")]
    class AndroidJNIHelper: __il::Il2CppObject {
        methods {
            static fn Box_Il2CppChar7(value: __il::Il2CppChar) -> crate::System::IntPtr = "Box";
            static fn Box__cordl_bool8(value: bool) -> crate::System::IntPtr = "Box";
            static fn Box_f32_5(value: f32) -> crate::System::IntPtr = "Box";
            static fn Box_f64_6(value: f64) -> crate::System::IntPtr = "Box";
            static fn Box_i16_2(value: i16) -> crate::System::IntPtr = "Box";
            static fn Box_i32_3(value: i32) -> crate::System::IntPtr = "Box";
            static fn Box_i64_4(value: i64) -> crate::System::IntPtr = "Box";
            static fn Box_i8_1(value: i8) -> crate::System::IntPtr = "Box";
            static fn Box_jvalue_Il2CppString_Il2CppString0(val: crate::UnityEngine::jvalue, boxedClass: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "Box";
            static fn ConvertFromJNIArray<ArrayType>(array: crate::System::IntPtr) -> ArrayType;
            static fn ConvertToJNIArray(array: __il::Gc<crate::System::Array>) -> crate::System::IntPtr;
            static fn CreateJNIArgArray_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::jvalue>> = "CreateJNIArgArray";
            static fn CreateJNIArgArray_Span_1_1(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, jniArgs: crate::System::Span_1<crate::UnityEngine::jvalue>) = "CreateJNIArgArray";
            static fn CreateJavaProxy(proxy: __il::Gc<crate::UnityEngine::AndroidJavaProxy>) -> crate::System::IntPtr;
            static fn CreateJavaRunnable(jrunnable: __il::Gc<crate::UnityEngine::AndroidJavaRunnable>) -> crate::System::IntPtr;
            static fn DeleteJNIArgArray_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, jniArgs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::jvalue>>) = "DeleteJNIArgArray";
            static fn DeleteJNIArgArray_Span_1_1(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, jniArgs: crate::System::Span_1<crate::UnityEngine::jvalue>) = "DeleteJNIArgArray";
            static fn GetConstructorID_Il2CppArray2(jclass: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> crate::System::IntPtr = "GetConstructorID";
            static fn GetConstructorID_Il2CppString1(javaClass: crate::System::IntPtr, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetConstructorID";
            static fn GetConstructorID_IntPtr0(javaClass: crate::System::IntPtr) -> crate::System::IntPtr = "GetConstructorID";
            static fn GetFieldID_Il2CppString1(javaClass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetFieldID";
            static fn GetFieldID_Il2CppString__cordl_bool2(javaClass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetFieldID";
            static fn GetFieldID_IntPtr_Il2CppString0(javaClass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetFieldID";
            static fn GetFieldID__cordl_bool3<FieldType>(jclass: crate::System::IntPtr, fieldName: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetFieldID";
            static fn GetMethodID_Il2CppArray__cordl_bool3(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_Il2CppArray__cordl_bool4<ReturnType>(jclass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_Il2CppString1(javaClass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_Il2CppString__cordl_bool2(javaClass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, isStatic: bool) -> crate::System::IntPtr = "GetMethodID";
            static fn GetMethodID_IntPtr_Il2CppString0(javaClass: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "GetMethodID";
            static fn GetSignature_Il2CppArray1(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn GetSignature_Il2CppArray2<ReturnType>(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn GetSignature_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "GetSignature";
            static fn GetUnboxMethod(obj: crate::System::IntPtr, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn Unbox_IntPtr_ByRefMut0(obj: crate::System::IntPtr, value: __il::ByRefMut<i8>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut1(obj: crate::System::IntPtr, value: __il::ByRefMut<i16>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut2(obj: crate::System::IntPtr, value: __il::ByRefMut<i32>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut3(obj: crate::System::IntPtr, value: __il::ByRefMut<i64>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut4(obj: crate::System::IntPtr, value: __il::ByRefMut<f32>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut5(obj: crate::System::IntPtr, value: __il::ByRefMut<f64>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut6(obj: crate::System::IntPtr, value: __il::ByRefMut<__il::Il2CppChar>) = "Unbox";
            static fn Unbox_IntPtr_ByRefMut7(obj: crate::System::IntPtr, value: __il::ByRefMut<bool>) = "Unbox";
            static fn get_debug() -> bool;
            static fn set_debug(value: bool);
        }
    }
}
