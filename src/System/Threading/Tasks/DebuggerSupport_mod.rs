use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+DebuggerSupport")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "DebuggerSupport", feature = "System+Threading+Tasks+DebuggerSupport")]
    class DebuggerSupport: __il::Il2CppObject {
        methods {
            static fn AddToActiveTasks(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            static fn AddToActiveTasksNonInlined(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            static fn RemoveFromActiveTasks(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            static fn RemoveFromActiveTasksNonInlined(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            static fn TraceOperationCompletion(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, task: __il::Gc<crate::System::Threading::Tasks::Task>, status: crate::Internal::Runtime::Augments::AsyncStatus);
            static fn TraceOperationCreation(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, task: __il::Gc<crate::System::Threading::Tasks::Task>, operationName: __il::Gc<__il::Il2CppString>, relatedContext: u64);
            static fn TraceOperationRelation(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, task: __il::Gc<crate::System::Threading::Tasks::Task>, relation: crate::System::Threading::Tasks::CausalityRelation);
            static fn TraceSynchronousWorkCompletion(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, work: crate::System::Threading::Tasks::CausalitySynchronousWork);
            static fn TraceSynchronousWorkStart(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, task: __il::Gc<crate::System::Threading::Tasks::Task>, work: crate::System::Threading::Tasks::CausalitySynchronousWork);
            static fn get_LoggingOn() -> bool;
        }
    }
}
