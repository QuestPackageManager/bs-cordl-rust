use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskContinuation")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskContinuation", feature = "System+Threading+Tasks+TaskContinuation")]
    class TaskContinuation: __il::Il2CppObject, contract = TaskContinuation_Methods {
        methods {
            static fn InlineIfPossibleOrElseQueue(task: __il::Gc<crate::System::Threading::Tasks::Task>, needsProtection: bool);
            ctor fn New();
            abstract(4) fn Run(completedTask: __il::Gc<crate::System::Threading::Tasks::Task>, bCanInlineContinuationTask: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
