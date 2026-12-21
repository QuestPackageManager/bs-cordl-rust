use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskToApm")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskToApm", feature = "System+Threading+Tasks+TaskToApm")]
    class TaskToApm: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Threading+Tasks+TaskToApm+TaskWrapperAsyncResult")]
            pub TaskWrapperAsyncResult = crate::System::Threading::Tasks::TaskToApm_TaskWrapperAsyncResult;
        }
        methods {
            static fn Begin(task: __il::Gc<crate::System::Threading::Tasks::Task>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            static fn End_IAsyncResult0(asyncResult: __il::Gc<crate::System::IAsyncResult>) = "End";
            static fn End_IAsyncResult1<TResult>(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> TResult = "End";
            static fn InvokeCallbackWhenTaskCompletes(antecedent: __il::Gc<crate::System::Threading::Tasks::Task>, callback: __il::Gc<crate::System::AsyncCallback>, asyncResult: __il::Gc<crate::System::IAsyncResult>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskToApm+TaskWrapperAsyncResult")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskToApm/TaskWrapperAsyncResult", feature = "System+Threading+Tasks+TaskToApm+TaskWrapperAsyncResult")]
    class TaskToApm_TaskWrapperAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub Task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _state: __il::Gc<__il::Il2CppObject>,
            pub _completedSynchronously: bool,
        }
        methods {
            ctor fn New(task: __il::Gc<crate::System::Threading::Tasks::Task>, state: __il::Gc<__il::Il2CppObject>, completedSynchronously: bool);
            inst fn System_IAsyncResult_get_AsyncState() -> __il::Gc<__il::Il2CppObject> = "System.IAsyncResult.get_AsyncState";
            inst fn System_IAsyncResult_get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle> = "System.IAsyncResult.get_AsyncWaitHandle";
            inst fn System_IAsyncResult_get_CompletedSynchronously() -> bool = "System.IAsyncResult.get_CompletedSynchronously";
            inst fn System_IAsyncResult_get_IsCompleted() -> bool = "System.IAsyncResult.get_IsCompleted";
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>, state: __il::Gc<__il::Il2CppObject>, completedSynchronously: bool) = ".ctor";
        }
    }
}
