use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+AsyncCausalityTracer")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "AsyncCausalityTracer", feature = "System+Threading+Tasks+AsyncCausalityTracer")]
    class AsyncCausalityTracer: __il::Il2CppObject {
        methods {
            static fn TraceOperationCompletion(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, taskId: i32, status: crate::System::Threading::Tasks::AsyncCausalityStatus);
            static fn TraceOperationCreation(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, taskId: i32, operationName: __il::Gc<__il::Il2CppString>, relatedContext: u64);
            static fn TraceSynchronousWorkCompletion(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, work: crate::System::Threading::Tasks::CausalitySynchronousWork);
            static fn TraceSynchronousWorkStart(traceLevel: crate::System::Threading::Tasks::CausalityTraceLevel, taskId: i32, work: crate::System::Threading::Tasks::CausalitySynchronousWork);
            static fn get_LoggingOn() -> bool;
        }
    }
}
