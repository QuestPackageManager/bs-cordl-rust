use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaObject")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaObject", feature = "UnityEngine+AndroidJavaObject")]
    class AndroidJavaObject: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_jobject: __il::Gc<crate::UnityEngine::GlobalJavaObjectRef>,
            pub m_jclass: __il::Gc<crate::UnityEngine::GlobalJavaObjectRef>,
        }
        methods {
            static fn AndroidJavaClassDeleteLocalRef(jclass: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AndroidJavaClass>;
            static fn AndroidJavaObjectDeleteLocalRef(jobject: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            inst fn CallStatic_Il2CppString0<T>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<T>>) = "CallStatic";
            inst fn CallStatic_Il2CppString2(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "CallStatic";
            inst fn CallStatic_Il2CppString4<ReturnType, T>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<T>>) -> ReturnType = "CallStatic";
            inst fn CallStatic_Il2CppString6<ReturnType>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "CallStatic";
            inst fn CallStatic_IntPtr1<T>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<T>>) = "CallStatic";
            inst fn CallStatic_IntPtr3(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "CallStatic";
            inst fn CallStatic_IntPtr5<ReturnType, T>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<T>>) -> ReturnType = "CallStatic";
            inst fn CallStatic_IntPtr7<ReturnType>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "CallStatic";
            inst fn Call_Il2CppString0<T>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<T>>) = "Call";
            inst fn Call_Il2CppString2(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Call";
            inst fn Call_Il2CppString4<ReturnType, T>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<T>>) -> ReturnType = "Call";
            inst fn Call_Il2CppString6<ReturnType>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "Call";
            inst fn Call_IntPtr1<T>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<T>>) = "Call";
            inst fn Call_IntPtr3(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Call";
            inst fn Call_IntPtr5<ReturnType, T>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<T>>) -> ReturnType = "Call";
            inst fn Call_IntPtr7<ReturnType>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "Call";
            inst fn CloneReference() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            inst fn DebugPrint_Il2CppString0(msg: __il::Gc<__il::Il2CppString>) = "DebugPrint";
            inst fn DebugPrint_Il2CppString_Il2CppString_Il2CppArray1(call: __il::Gc<__il::Il2CppString>, methodName: __il::Gc<__il::Il2CppString>, signature: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "DebugPrint";
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            static fn FromJavaArray<ReturnType>(jobject: crate::System::IntPtr) -> ReturnType;
            static fn FromJavaArrayDeleteLocalRef<ReturnType>(jobject: crate::System::IntPtr) -> ReturnType;
            inst fn GetRawClass() -> crate::System::IntPtr;
            inst fn GetRawObject() -> crate::System::IntPtr;
            inst fn GetStatic_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>) -> FieldType = "GetStatic";
            inst fn GetStatic_IntPtr1<FieldType>(fieldID: crate::System::IntPtr) -> FieldType = "GetStatic";
            inst fn Get_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>) -> FieldType = "Get";
            inst fn Get_IntPtr1<FieldType>(fieldID: crate::System::IntPtr) -> FieldType = "Get";
            ctor fn New_8();
            ctor fn New_Il2CppString_Il2CppArray0(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_Il2CppString_Il2CppArray1(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaObject>>>);
            ctor fn New_Il2CppString_Il2CppArray2(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaClass>>>);
            ctor fn New_Il2CppString_Il2CppArray3(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaProxy>>>);
            ctor fn New_Il2CppString_Il2CppArray4(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaRunnable>>>);
            ctor fn New_Il2CppString_Il2CppArray5(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_IntPtr6(jobject: crate::System::IntPtr);
            ctor fn New_IntPtr_IntPtr_Il2CppArray7(clazz: crate::System::IntPtr, constructorID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn SetStatic_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>, val: FieldType) = "SetStatic";
            inst fn SetStatic_IntPtr1<FieldType>(fieldID: crate::System::IntPtr, val: FieldType) = "SetStatic";
            inst fn Set_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>, val: FieldType) = "Set";
            inst fn Set_IntPtr1<FieldType>(fieldID: crate::System::IntPtr, val: FieldType) = "Set";
            inst fn _AndroidJavaObject_Il2CppString0(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_AndroidJavaObject";
            inst fn _AndroidJavaObject_IntPtr1(constructorID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_AndroidJavaObject";
            inst fn _CallStatic_Il2CppString0(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_CallStatic";
            inst fn _CallStatic_Il2CppString2<ReturnType>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "_CallStatic";
            inst fn _CallStatic_IntPtr1(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_CallStatic";
            inst fn _CallStatic_IntPtr3<ReturnType>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "_CallStatic";
            inst fn _Call_Il2CppString0(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_Call";
            inst fn _Call_Il2CppString2<ReturnType>(methodName: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "_Call";
            inst fn _Call_IntPtr1(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "_Call";
            inst fn _Call_IntPtr3<ReturnType>(methodID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> ReturnType = "_Call";
            inst fn _GetRawClass() -> crate::System::IntPtr;
            inst fn _GetRawObject() -> crate::System::IntPtr;
            inst fn _GetStatic_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>) -> FieldType = "_GetStatic";
            inst fn _GetStatic_IntPtr1<FieldType>(fieldID: crate::System::IntPtr) -> FieldType = "_GetStatic";
            inst fn _Get_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>) -> FieldType = "_Get";
            inst fn _Get_IntPtr1<FieldType>(fieldID: crate::System::IntPtr) -> FieldType = "_Get";
            inst fn _SetStatic_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>, val: FieldType) = "_SetStatic";
            inst fn _SetStatic_IntPtr1<FieldType>(fieldID: crate::System::IntPtr, val: FieldType) = "_SetStatic";
            inst fn _Set_Il2CppString0<FieldType>(fieldName: __il::Gc<__il::Il2CppString>, val: FieldType) = "_Set";
            inst fn _Set_IntPtr1<FieldType>(fieldID: crate::System::IntPtr, val: FieldType) = "_Set";
            inst fn _ctor_8() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray0(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaObject>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray2(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaClass>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray3(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaProxy>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray4(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AndroidJavaRunnable>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray5(className: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_IntPtr6(jobject: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_IntPtr_IntPtr_Il2CppArray7(clazz: crate::System::IntPtr, constructorID: crate::System::IntPtr, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
        }
    }
}
