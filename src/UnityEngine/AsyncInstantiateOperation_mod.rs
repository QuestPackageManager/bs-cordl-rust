use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AsyncInstantiateOperation")]
cordl_type! {
    #[il2cpp("UnityEngine", "AsyncInstantiateOperation", feature = "UnityEngine+AsyncInstantiateOperation")]
    class AsyncInstantiateOperation: crate::UnityEngine::AsyncOperation {
        fields {
            pub m_Result: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>,
            pub m_CancellationToken: crate::System::Threading::CancellationToken,
        }
        methods {
            virtual(4) fn CreateResultArray(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            inst fn IsCancellationRequested() -> bool;
            ctor fn New(ptr: crate::System::IntPtr, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn _ctor(ptr: crate::System::IntPtr, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}
