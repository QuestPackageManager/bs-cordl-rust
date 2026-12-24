use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AsyncComputeOperation_1")]
cordl_type! {
    #[il2cpp("", "AsyncComputeOperation`1", feature = "AsyncComputeOperation_1")]
    class AsyncComputeOperation_1<T>: crate::GlobalNamespace::AsyncComputeOperation, contract = AsyncComputeOperation_1_Methods {
        fields {
            pub _tcs: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<T>>,
        }
        methods {
            inst fn Cancel();
            inst fn Complete(computeResult: T);
            abstract(5) fn Compute() -> T;
            inst fn Execute(disposed: bool);
            inst fn Fail(ex: __il::Gc<crate::System::Exception>);
            virtual(6) fn Finally();
            inst fn IsValidRequest() -> bool;
            ctor fn New(timeoutMs: i32);
            inst fn _ctor(timeoutMs: i32) = ".ctor";
            inst fn get_task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
        }
    }
}
