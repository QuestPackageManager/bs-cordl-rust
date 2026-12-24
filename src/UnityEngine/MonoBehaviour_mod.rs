use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MonoBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine", "MonoBehaviour", feature = "UnityEngine+MonoBehaviour")]
    class MonoBehaviour: crate::UnityEngine::Behaviour, marker = UnityObject {
        fields {
            pub m_CancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            inst fn CancelInvoke_0() = "CancelInvoke";
            inst fn CancelInvoke_Il2CppString1(methodName: __il::Gc<__il::Il2CppString>) = "CancelInvoke";
            static fn CancelInvoke_Injected(_cordl_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn CancelInvoke_MonoBehaviour_Il2CppString2(_cordl_self: __il::Gc<crate::UnityEngine::MonoBehaviour>, methodName: __il::Gc<__il::Il2CppString>) = "CancelInvoke";
            inst fn GetScriptClassName() -> __il::Gc<__il::Il2CppString>;
            static fn GetScriptClassName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Internal_CancelInvokeAll(_cordl_self: __il::Gc<crate::UnityEngine::MonoBehaviour>);
            static fn Internal_CancelInvokeAll_Injected(_cordl_self: crate::System::IntPtr);
            static fn Internal_IsInvokingAll(_cordl_self: __il::Gc<crate::UnityEngine::MonoBehaviour>) -> bool;
            static fn Internal_IsInvokingAll_Injected(_cordl_self: crate::System::IntPtr) -> bool;
            inst fn Invoke(methodName: __il::Gc<__il::Il2CppString>, _cordl_time: f32);
            static fn InvokeDelayed(_cordl_self: __il::Gc<crate::UnityEngine::MonoBehaviour>, methodName: __il::Gc<__il::Il2CppString>, _cordl_time: f32, repeatRate: f32);
            static fn InvokeDelayed_Injected(_cordl_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_time: f32, repeatRate: f32);
            inst fn InvokeRepeating(methodName: __il::Gc<__il::Il2CppString>, _cordl_time: f32, repeatRate: f32);
            inst fn IsInvoking_0() -> bool = "IsInvoking";
            inst fn IsInvoking_Il2CppString1(methodName: __il::Gc<__il::Il2CppString>) -> bool = "IsInvoking";
            static fn IsInvoking_Injected(_cordl_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn IsInvoking_MonoBehaviour_Il2CppString2(_cordl_self: __il::Gc<crate::UnityEngine::MonoBehaviour>, methodName: __il::Gc<__il::Il2CppString>) -> bool = "IsInvoking";
            static fn IsObjectMonoBehaviour(obj: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn IsObjectMonoBehaviour_Injected(obj: crate::System::IntPtr) -> bool;
            ctor fn New();
            inst fn OnCancellationTokenCreated();
            static fn OnCancellationTokenCreated_Injected(_unity_self: crate::System::IntPtr);
            inst fn RaiseCancellation();
            inst fn StartCoroutineManaged(methodName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            inst fn StartCoroutineManaged2(enumerator: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            static fn StartCoroutineManaged2_Injected(_unity_self: crate::System::IntPtr, enumerator: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            static fn StartCoroutineManaged_Injected(_unity_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            inst fn StartCoroutine_Auto(routine: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            inst fn StartCoroutine_IEnumerator2(routine: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine> = "StartCoroutine";
            inst fn StartCoroutine_Il2CppString0(methodName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Coroutine> = "StartCoroutine";
            inst fn StartCoroutine_Il2CppString_Il2CppObject1(methodName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::Coroutine> = "StartCoroutine";
            inst fn StopAllCoroutines();
            static fn StopAllCoroutines_Injected(_unity_self: crate::System::IntPtr);
            inst fn StopCoroutineFromEnumeratorManaged(routine: __il::Gc<crate::System::Collections::IEnumerator>);
            static fn StopCoroutineFromEnumeratorManaged_Injected(_unity_self: crate::System::IntPtr, routine: __il::Gc<crate::System::Collections::IEnumerator>);
            inst fn StopCoroutineManaged(routine: __il::Gc<crate::UnityEngine::Coroutine>);
            static fn StopCoroutineManaged_Injected(_unity_self: crate::System::IntPtr, routine: crate::System::IntPtr);
            inst fn StopCoroutine_Coroutine1(routine: __il::Gc<crate::UnityEngine::Coroutine>) = "StopCoroutine";
            inst fn StopCoroutine_IEnumerator0(routine: __il::Gc<crate::System::Collections::IEnumerator>) = "StopCoroutine";
            inst fn StopCoroutine_Il2CppString2(methodName: __il::Gc<__il::Il2CppString>) = "StopCoroutine";
            static fn StopCoroutine_Injected(_unity_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn _ctor() = ".ctor";
            inst fn get_destroyCancellationToken() -> crate::System::Threading::CancellationToken;
            inst fn get_didAwake() -> bool;
            static fn get_didAwake_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_didStart() -> bool;
            static fn get_didStart_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useGUILayout() -> bool;
            static fn get_useGUILayout_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn print(message: __il::Gc<__il::Il2CppObject>);
            inst fn set_useGUILayout(value: bool);
            static fn set_useGUILayout_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
