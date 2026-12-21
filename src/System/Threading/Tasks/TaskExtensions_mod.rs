use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskExtensions")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskExtensions", feature = "System+Threading+Tasks+TaskExtensions")]
    class TaskExtensions: __il::Il2CppObject {
        methods {
            static fn Unwrap<TResult>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
        }
    }
}
