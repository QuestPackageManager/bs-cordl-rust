use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observable")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "Observable", feature = "UnityEngine+InputSystem+Utilities+Observable")]
    class Observable: __il::Il2CppObject {
        methods {
            static fn Call<TValue>(source: __il::Gc<crate::System::IObservable_1<TValue>>, action: __il::Gc<crate::System::Action_1<TValue>>) -> __il::Gc<crate::System::IDisposable>;
            static fn CallOnce<TValue>(source: __il::Gc<crate::System::IObservable_1<TValue>>, action: __il::Gc<crate::System::Action_1<TValue>>) -> __il::Gc<crate::System::IDisposable>;
            static fn ForDevice_IObservable_1_1<TDevice>(source: __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>) -> __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>> = "ForDevice";
            static fn ForDevice_InputDevice0(source: __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>> = "ForDevice";
            static fn Select<TSource, TResult>(source: __il::Gc<crate::System::IObservable_1<TSource>>, filter: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::IObservable_1<TResult>>;
            static fn SelectMany<TSource, TResult>(source: __il::Gc<crate::System::IObservable_1<TSource>>, filter: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>) -> __il::Gc<crate::System::IObservable_1<TResult>>;
            static fn Take<TValue>(source: __il::Gc<crate::System::IObservable_1<TValue>>, count: i32) -> __il::Gc<crate::System::IObservable_1<TValue>>;
            static fn Where<TValue>(source: __il::Gc<crate::System::IObservable_1<TValue>>, predicate: __il::Gc<crate::System::Func_2<TValue, bool>>) -> __il::Gc<crate::System::IObservable_1<TValue>>;
        }
    }
}
