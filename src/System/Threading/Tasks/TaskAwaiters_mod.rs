use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskAwaiters")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskAwaiters", feature = "System+Threading+Tasks+TaskAwaiters")]
    class TaskAwaiters: __il::Il2CppObject {
        methods {
            static fn ForceAsync(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> crate::System::Threading::Tasks::ForceAsyncAwaiter;
        }
    }
}
