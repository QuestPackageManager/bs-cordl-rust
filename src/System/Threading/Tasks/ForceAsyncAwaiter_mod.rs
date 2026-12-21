use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ForceAsyncAwaiter")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ForceAsyncAwaiter", feature = "System+Threading+Tasks+ForceAsyncAwaiter")]
    struct ForceAsyncAwaiter {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub _task: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Threading::Tasks::ForceAsyncAwaiter;
            inst fn GetResult();
            inst fn OnCompleted(action: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(action: __il::Gc<crate::System::Action>);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
