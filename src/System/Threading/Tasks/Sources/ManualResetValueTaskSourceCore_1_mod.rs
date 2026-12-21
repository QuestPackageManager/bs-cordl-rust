use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Sources+ManualResetValueTaskSourceCore_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks.Sources", "ManualResetValueTaskSourceCore`1", feature = "System+Threading+Tasks+Sources+ManualResetValueTaskSourceCore_1")]
    struct ManualResetValueTaskSourceCore_1<TResult> {
        fields {
            pub _continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub _continuationState: __il::Gc<__il::Il2CppObject>,
            pub _executionContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub _capturedContext: __il::Gc<__il::Il2CppObject>,
            pub _completed: bool,
            pub _result: TResult,
            pub _error: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub _version: i16,
            pub _RunContinuationsAsynchronously_k__BackingField: bool,
        }
        methods {
            inst fn GetResult(token: i16) -> TResult;
            inst fn GetStatus(token: i16) -> crate::System::Threading::Tasks::Sources::ValueTaskSourceStatus;
            inst fn InvokeContinuation();
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, token: i16, flags: crate::System::Threading::Tasks::Sources::ValueTaskSourceOnCompletedFlags);
            inst fn Reset();
            inst fn SetException(error: __il::Gc<crate::System::Exception>);
            inst fn SetResult(result: TResult);
            inst fn SignalCompletion();
            inst fn ValidateToken(token: i16);
            inst fn get_RunContinuationsAsynchronously() -> bool;
            inst fn get_Version() -> i16;
        }
    }
}
