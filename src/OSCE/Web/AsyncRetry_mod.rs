use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+AsyncRetry")]
cordl_type! {
    #[il2cpp("OSCE.Web", "AsyncRetry", feature = "OSCE+Web+AsyncRetry")]
    class AsyncRetry: __il::Il2CppObject {
        methods {
            static fn RetryOn<TException>(maxTries: i32, function: __il::Gc<crate::System::Func_2<crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task>>>, cancelToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
