use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+DelegateHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "DelegateHelpers", feature = "UnityEngine+InputSystem+Utilities+DelegateHelpers")]
    class DelegateHelpers: __il::Il2CppObject {
        methods {
            static fn InvokeCallbacksSafe_AndInvokeReturnedActions<TValue>(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Func_2<TValue, __il::Gc<crate::System::Action>>>>>, argument: TValue, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>);
            static fn InvokeCallbacksSafe_AnyCallbackReturnsObject<TValue, TReturn>(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Func_2<TValue, TReturn>>>>, argument: TValue, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn InvokeCallbacksSafe_AnyCallbackReturnsTrue<TValue1, TValue2>(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Func_3<TValue1, TValue2, bool>>>>, argument1: TValue1, argument2: TValue2, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn InvokeCallbacksSafe_ProfilerMarker_Il2CppString_Il2CppObject0(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action>>>, marker: crate::Unity::Profiling::ProfilerMarker, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "InvokeCallbacksSafe";
            static fn InvokeCallbacksSafe_TValue1_TValue2_ProfilerMarker_Il2CppString_Il2CppObject2<TValue1, TValue2>(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<TValue1, TValue2>>>>, argument1: TValue1, argument2: TValue2, marker: crate::Unity::Profiling::ProfilerMarker, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "InvokeCallbacksSafe";
            static fn InvokeCallbacksSafe_TValue_Il2CppString_Il2CppObject1<TValue>(callbacks: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<TValue>>>>, argument: TValue, callbackName: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "InvokeCallbacksSafe";
        }
    }
}
