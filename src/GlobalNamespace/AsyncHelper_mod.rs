use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AsyncHelper")]
cordl_type! {
    #[il2cpp("", "AsyncHelper", feature = "AsyncHelper")]
    class AsyncHelper: __il::Il2CppObject {
        methods {
            static fn AnyTaskTrueNonAlloc(tasks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::Tasks::Task_1<bool>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn RunSync_Func_1_0(asyncTask: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) = "RunSync";
            static fn RunSync_Func_1_1<T>(asyncTask: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>) -> T = "RunSync";
        }
    }
}
