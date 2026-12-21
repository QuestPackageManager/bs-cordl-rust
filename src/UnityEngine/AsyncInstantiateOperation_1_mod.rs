use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AsyncInstantiateOperation_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "AsyncInstantiateOperation`1", feature = "UnityEngine+AsyncInstantiateOperation_1")]
    class AsyncInstantiateOperation_1<T>: crate::UnityEngine::AsyncInstantiateOperation {
        methods {
            virtual(4) fn CreateResultArray(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            ctor fn New(ptr: crate::System::IntPtr, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn _ctor(ptr: crate::System::IntPtr, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}
