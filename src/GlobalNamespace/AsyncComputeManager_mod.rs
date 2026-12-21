use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AsyncComputeManager")]
cordl_type! {
    #[il2cpp("", "AsyncComputeManager", feature = "AsyncComputeManager")]
    class AsyncComputeManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IAsyncComputeManager,
            crate::System::IDisposable,
        }
        fields {
            pub _asyncComputeRequests: __il::Gc<crate::System::Collections::Concurrent::BlockingCollection_1<__il::Gc<crate::GlobalNamespace::AsyncComputeOperation>>>,
            pub _computeThread: __il::Gc<crate::System::Threading::Thread>,
            pub _disposed: bool,
        }
        methods {
            inst fn BeginOperation_AsyncComputeOperation0(operation: __il::Gc<crate::GlobalNamespace::AsyncComputeOperation>) = "BeginOperation";
            inst fn BeginOperation_AsyncComputeOperation_1_1<T>(operation: __il::Gc<crate::GlobalNamespace::AsyncComputeOperation_1<T>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "BeginOperation";
            inst fn ComputeThreadRun();
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
