use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncTaskCache")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncTaskCache", feature = "System+Runtime+CompilerServices+AsyncTaskCache")]
    class AsyncTaskCache: __il::Il2CppObject {
        methods {
            static fn CreateCacheableTask<TResult>(result: TResult) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            static fn CreateInt32Tasks() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<i32>>>>;
        }
    }
}
