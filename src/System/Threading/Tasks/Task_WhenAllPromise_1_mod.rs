use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task+WhenAllPromise_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task/WhenAllPromise`1", feature = "System+Threading+Tasks+Task+WhenAllPromise_1")]
    class Task_WhenAllPromise_1<T>: crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<T>>> {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        fields {
            pub m_tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>,
            pub m_count: i32,
        }
        methods {
            inst fn Invoke(ignored: __il::Gc<crate::System::Threading::Tasks::Task>);
            ctor fn New(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>);
            inst fn _ctor(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>) = ".ctor";
            inst fn get_InvokeMayRunArbitraryCode() -> bool;
            virtual(11) fn get_ShouldNotifyDebuggerOfWaitCompletion() -> bool;
        }
    }
}
