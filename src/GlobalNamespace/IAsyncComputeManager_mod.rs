use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAsyncComputeManager")]
cordl_type! {
    #[il2cpp("", "IAsyncComputeManager", feature = "IAsyncComputeManager")]
    interface IAsyncComputeManager, contract = IAsyncComputeManager_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn BeginOperation_AsyncComputeOperation0(asyncComputeOperation: __il::Gc<crate::GlobalNamespace::AsyncComputeOperation>) = "BeginOperation";
            virtual(1) fn BeginOperation_AsyncComputeOperation_1_1<T>(asyncComputeOperation: __il::Gc<crate::GlobalNamespace::AsyncComputeOperation_1<T>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "BeginOperation";
        }
    }
}
