use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task+WhenAllPromise")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task/WhenAllPromise", feature = "System+Threading+Tasks+Task+WhenAllPromise")]
    class Task_WhenAllPromise: crate::System::Threading::Tasks::Task_1<crate::System::Threading::Tasks::VoidTaskResult> {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        fields {
            pub m_tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>,
            pub m_count: i32,
        }
        methods {
            inst fn Invoke(ignored: __il::Gc<crate::System::Threading::Tasks::Task>);
            ctor fn New(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>);
            inst fn _ctor(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>) = ".ctor";
            inst fn get_InvokeMayRunArbitraryCode() -> bool;
            virtual(11) fn get_ShouldNotifyDebuggerOfWaitCompletion() -> bool;
        }
    }
}
