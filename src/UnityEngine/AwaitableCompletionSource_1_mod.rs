use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AwaitableCompletionSource_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "AwaitableCompletionSource`1", feature = "UnityEngine+AwaitableCompletionSource_1")]
    class AwaitableCompletionSource_1<T>: __il::Il2CppObject {
        fields {
            pub _state: i32,
            pub _Awaitable_k__BackingField: __il::Gc<crate::UnityEngine::Awaitable_1<T>>,
        }
        methods {
            inst fn CheckAndAcquireCompletionState() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult(value: __il::ByRef<T>);
            inst fn TrySetException(exception: __il::Gc<crate::System::Exception>) -> bool;
            inst fn TrySetResult(value: __il::ByRef<T>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Awaitable() -> __il::Gc<crate::UnityEngine::Awaitable_1<T>>;
            inst fn set_Awaitable(value: __il::Gc<crate::UnityEngine::Awaitable_1<T>>);
        }
    }
}
