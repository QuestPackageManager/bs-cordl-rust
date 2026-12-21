use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task", feature = "System+Threading+Tasks+Task")]
    class Task: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
            crate::System::IDisposable,
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub m_taskId: i32,
            pub m_action: __il::Gc<crate::System::Delegate>,
            pub m_stateObject: __il::Gc<__il::Il2CppObject>,
            pub m_taskScheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>,
            pub m_parent: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub m_stateFlags: i32,
            pub m_continuationObject: __il::Gc<__il::Il2CppObject>,
            pub m_contingentProperties: __il::Gc<crate::System::Threading::Tasks::Task_ContingentProperties>,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+Task+ContingentProperties")]
            pub ContingentProperties = crate::System::Threading::Tasks::Task_ContingentProperties;
            #[cfg(feature = "System+Threading+Tasks+Task+DelayPromise")]
            pub DelayPromise = crate::System::Threading::Tasks::Task_DelayPromise;
            #[cfg(feature = "System+Threading+Tasks+Task+SetOnInvokeMres")]
            pub SetOnInvokeMres = crate::System::Threading::Tasks::Task_SetOnInvokeMres;
            #[cfg(feature = "System+Threading+Tasks+Task+WhenAllPromise")]
            pub WhenAllPromise = crate::System::Threading::Tasks::Task_WhenAllPromise;
            #[cfg(feature = "System+Threading+Tasks+Task+WhenAllPromise_1")]
            pub WhenAllPromise_1<T> = crate::System::Threading::Tasks::Task_WhenAllPromise_1<T>;
        }
        methods {
            inst fn AddCompletionAction_ITaskCompletionAction0(action: __il::Gc<crate::System::Threading::Tasks::ITaskCompletionAction>) = "AddCompletionAction";
            inst fn AddCompletionAction__cordl_bool1(action: __il::Gc<crate::System::Threading::Tasks::ITaskCompletionAction>, addBeforeOthers: bool) = "AddCompletionAction";
            inst fn AddException_Il2CppObject0(exceptionObject: __il::Gc<__il::Il2CppObject>) = "AddException";
            inst fn AddException__cordl_bool1(exceptionObject: __il::Gc<__il::Il2CppObject>, representsCancellation: bool) = "AddException";
            inst fn AddExceptionsFromChildren();
            inst fn AddNewChild();
            inst fn AddTaskContinuation(tc: __il::Gc<__il::Il2CppObject>, addBeforeOthers: bool) -> bool;
            inst fn AddTaskContinuationComplex(tc: __il::Gc<__il::Il2CppObject>, addBeforeOthers: bool) -> bool;
            static fn AddToActiveTasks(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> bool;
            static fn AnyTaskRequiresNotifyDebuggerOfWaitCompletion(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> bool;
            inst fn AssignCancellationToken(cancellationToken: crate::System::Threading::CancellationToken, antecedent: __il::Gc<crate::System::Threading::Tasks::Task>, continuation: __il::Gc<crate::System::Threading::Tasks::TaskContinuation>);
            inst fn AtomicStateUpdate_ByRefMut1(newBits: i32, illegalBits: i32, oldFlags: __il::ByRefMut<i32>) -> bool = "AtomicStateUpdate";
            inst fn AtomicStateUpdate_i32_i32_0(newBits: i32, illegalBits: i32) -> bool = "AtomicStateUpdate";
            inst fn CancellationCleanupLogic();
            inst fn ConfigureAwait(continueOnCapturedContext: bool) -> crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable;
            inst fn ContinueWithCore(continuationTask: __il::Gc<crate::System::Threading::Tasks::Task>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, cancellationToken: crate::System::Threading::CancellationToken, options: crate::System::Threading::Tasks::TaskContinuationOptions);
            inst fn ContinueWith_Action_1_0(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_1_TaskScheduler_CancellationToken_TaskContinuationOptions1(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task>>>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_2_Il2CppObject_CancellationToken_TaskContinuationOptions_TaskScheduler2(continuationAction: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Threading::Tasks::Task>, __il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_2_Il2CppObject_TaskScheduler_CancellationToken_TaskContinuationOptions3(continuationAction: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Threading::Tasks::Task>, __il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            static fn CreateUnwrapPromise<TResult>(outerTask: __il::Gc<crate::System::Threading::Tasks::Task>, lookForOce: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            static fn CreationOptionsFromContinuationOptions(continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, creationOptions: __il::ByRefMut<crate::System::Threading::Tasks::TaskCreationOptions>, internalOptions: __il::ByRefMut<crate::System::Threading::Tasks::InternalTaskOptions>);
            static fn Delay_TimeSpan0(delay: crate::System::TimeSpan) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Delay";
            static fn Delay_TimeSpan_CancellationToken1(delay: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Delay";
            static fn Delay_i32_2(millisecondsDelay: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Delay";
            static fn Delay_i32_CancellationToken3(millisecondsDelay: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Delay";
            inst fn Dispose_0() = "Dispose";
            virtual(12) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DisregardChild();
            inst fn EnsureContingentPropertiesInitialized(needsProtection: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_ContingentProperties>;
            inst fn EnsureContingentPropertiesInitializedCore(needsProtection: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_ContingentProperties>;
            inst fn Execute();
            inst fn ExecuteEntry(bPreventDoubleExecution: bool) -> bool;
            inst fn ExecuteWithThreadLocal(currentTaskSlot: __il::ByRefMut<__il::Gc<crate::System::Threading::Tasks::Task>>);
            static fn ExecutionContextCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn Finish(bUserDelegateExecuted: bool);
            inst fn FinishContinuations();
            inst fn FinishStageThree();
            inst fn FinishStageTwo();
            static fn FromCanceled_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromCanceled";
            static fn FromCanceled_CancellationToken1<TResult>(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromCanceled";
            static fn FromCancellation_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromCancellation";
            static fn FromCancellation_CancellationToken1<TResult>(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromCancellation";
            static fn FromCancellation_OperationCanceledException2<TResult>(exception: __il::Gc<crate::System::OperationCanceledException>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromCancellation";
            static fn FromException_Exception0(exception: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromException";
            static fn FromException_Exception1<TResult>(exception: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromException";
            static fn FromResult<TResult>(result: TResult) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::TaskAwaiter;
            inst fn GetCancellationExceptionDispatchInfo() -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn GetExceptionDispatchInfos() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>;
            inst fn GetExceptions(includeTaskCanceledExceptions: bool) -> __il::Gc<crate::System::AggregateException>;
            inst fn HandleException(unhandledException: __il::Gc<crate::System::Exception>);
            virtual(13) fn InnerInvoke();
            inst fn InternalCancel(bCancelNonExecutingOnly: bool) -> bool;
            static fn InternalCurrentIfAttached(creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalRunSynchronously(scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, waitForCompletion: bool);
            static fn InternalStartNew(creatingTask: __il::Gc<crate::System::Threading::Tasks::Task>, action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, options: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWait(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            static fn InternalWhenAll_Il2CppArray0(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "InternalWhenAll";
            static fn InternalWhenAll_Il2CppArray1<TResult>(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<TResult>>>> = "InternalWhenAll";
            static fn IsCompletedMethod(flags: i32) -> bool;
            inst fn LogFinishCompletionNotification();
            inst fn MarkAborted(e: __il::Gc<crate::System::Threading::ThreadAbortException>);
            inst fn MarkStarted() -> bool;
            ctor fn New_1();
            ctor fn New_Action_CancellationToken3(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken);
            ctor fn New_Delegate_Il2CppObject_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler4(action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            ctor fn New_Il2CppObject_TaskCreationOptions__cordl_bool2(state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, promiseStyle: bool);
            ctor fn New__cordl_bool_TaskCreationOptions_CancellationToken0(canceled: bool, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, ct: crate::System::Threading::CancellationToken);
            inst fn NotifyDebuggerOfWaitCompletion();
            inst fn NotifyDebuggerOfWaitCompletionIfNecessary() -> bool;
            static fn OptionsMethod(flags: i32) -> crate::System::Threading::Tasks::TaskCreationOptions;
            inst fn ProcessChildCompletion(childTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn RecordInternalCancellationRequest_0() = "RecordInternalCancellationRequest";
            inst fn RecordInternalCancellationRequest_CancellationToken1(tokenToRecord: crate::System::Threading::CancellationToken) = "RecordInternalCancellationRequest";
            inst fn RecordInternalCancellationRequest_CancellationToken_Il2CppObject2(tokenToRecord: crate::System::Threading::CancellationToken, cancellationException: __il::Gc<__il::Il2CppObject>) = "RecordInternalCancellationRequest";
            inst fn RemoveContinuation(continuationObject: __il::Gc<__il::Il2CppObject>);
            static fn RemoveFromActiveTasks(taskId: i32);
            static fn Run_Action0(action: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            static fn Run_Action_CancellationToken1(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            static fn Run_Func_1_2<TResult>(function: __il::Gc<crate::System::Func_1<TResult>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "Run";
            static fn Run_Func_1_4(function: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            static fn Run_Func_1_6<TResult>(function: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "Run";
            static fn Run_Func_1_CancellationToken3<TResult>(function: __il::Gc<crate::System::Func_1<TResult>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "Run";
            static fn Run_Func_1_CancellationToken5(function: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            static fn Run_Func_1_CancellationToken7<TResult>(function: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "Run";
            inst fn ScheduleAndStart(needsProtection: bool);
            inst fn SetCancellationAcknowledged();
            inst fn SetContinuationForAwait(continuationAction: __il::Gc<crate::System::Action>, continueOnCapturedContext: bool, flowExecutionContext: bool);
            inst fn SetNotificationForWaitCompletion(enabled: bool);
            inst fn SpinThenBlockingWait(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            inst fn SpinWait(millisecondsTimeout: i32) -> bool;
            inst fn System_IAsyncResult_get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle> = "System.IAsyncResult.get_AsyncWaitHandle";
            inst fn System_IAsyncResult_get_CompletedSynchronously() -> bool = "System.IAsyncResult.get_CompletedSynchronously";
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            static fn TaskCancelCallback(o: __il::Gc<__il::Il2CppObject>);
            inst fn TaskConstructorCore(action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            inst fn ThrowIfExceptional(includeTaskCanceledExceptions: bool);
            inst fn TrySetCanceled_CancellationToken0(tokenToRecord: crate::System::Threading::CancellationToken) -> bool = "TrySetCanceled";
            inst fn TrySetCanceled_Il2CppObject1(tokenToRecord: crate::System::Threading::CancellationToken, cancellationException: __il::Gc<__il::Il2CppObject>) -> bool = "TrySetCanceled";
            inst fn TrySetException(exceptionObject: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn UpdateExceptionObservedStatus();
            inst fn Wait_0() = "Wait";
            inst fn Wait_i32_CancellationToken1(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool = "Wait";
            static fn WhenAll_IEnumerable_1_0(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WhenAll";
            static fn WhenAll_IEnumerable_1_2<TResult>(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<TResult>>>> = "WhenAll";
            static fn WhenAll_Il2CppArray1(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WhenAll";
            static fn WhenAll_Il2CppArray3<TResult>(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<TResult>>>> = "WhenAll";
            static fn WhenAny_IEnumerable_1_1(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task>>> = "WhenAny";
            static fn WhenAny_IEnumerable_1_3<TResult>(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>> = "WhenAny";
            static fn WhenAny_Il2CppArray0(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task>>> = "WhenAny";
            static fn WhenAny_Il2CppArray2<TResult>(tasks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>> = "WhenAny";
            inst fn WrappedTryRunInline() -> bool;
            static fn Yield() -> crate::System::Runtime::CompilerServices::YieldAwaitable;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Action_CancellationToken3(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn _ctor_Delegate_Il2CppObject_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler4(action: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
            inst fn _ctor_Il2CppObject_TaskCreationOptions__cordl_bool2(state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, promiseStyle: bool) = ".ctor";
            inst fn _ctor__cordl_bool_TaskCreationOptions_CancellationToken0(canceled: bool, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, ct: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_CancellationToken() -> crate::System::Threading::CancellationToken;
            inst fn get_CapturedContext() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn get_CompletedEvent() -> __il::Gc<crate::System::Threading::ManualResetEventSlim>;
            static fn get_CompletedTask() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn get_CreationOptions() -> crate::System::Threading::Tasks::TaskCreationOptions;
            static fn get_CurrentStackGuard() -> __il::Gc<crate::System::Threading::Tasks::StackGuard>;
            inst fn get_Exception() -> __il::Gc<crate::System::AggregateException>;
            inst fn get_ExceptionRecorded() -> bool;
            inst fn get_ExecutingTaskScheduler() -> __il::Gc<crate::System::Threading::Tasks::TaskScheduler>;
            static fn get_Factory() -> __il::Gc<crate::System::Threading::Tasks::TaskFactory>;
            inst fn get_Id() -> i32;
            static fn get_InternalCurrent() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn get_IsCanceled() -> bool;
            inst fn get_IsCancellationAcknowledged() -> bool;
            inst fn get_IsCancellationRequested() -> bool;
            inst fn get_IsCompleted() -> bool;
            inst fn get_IsCompletedSuccessfully() -> bool;
            inst fn get_IsDelegateInvoked() -> bool;
            inst fn get_IsExceptionObservedByParent() -> bool;
            inst fn get_IsFaulted() -> bool;
            inst fn get_IsWaitNotificationEnabled() -> bool;
            inst fn get_IsWaitNotificationEnabledOrNotRanToCompletion() -> bool;
            inst fn get_Options() -> crate::System::Threading::Tasks::TaskCreationOptions;
            virtual(11) fn get_ShouldNotifyDebuggerOfWaitCompletion() -> bool;
            inst fn get_Status() -> crate::System::Threading::Tasks::TaskStatus;
            inst fn set_CapturedContext(value: __il::Gc<crate::System::Threading::ExecutionContext>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task+ContingentProperties")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task/ContingentProperties", feature = "System+Threading+Tasks+Task+ContingentProperties")]
    class Task_ContingentProperties: __il::Il2CppObject {
        fields {
            pub m_capturedContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub m_completionEvent: __il::Gc<crate::System::Threading::ManualResetEventSlim>,
            pub m_exceptionsHolder: __il::Gc<crate::System::Threading::Tasks::TaskExceptionHolder>,
            pub m_cancellationToken: crate::System::Threading::CancellationToken,
            pub m_cancellationRegistration: __il::Gc<__il::Il2CppObject>,
            pub m_internalCancellationRequested: i32,
            pub m_completionCountdown: i32,
            pub m_exceptionalChildren: __il::Gc<crate::System::Collections::Generic::LowLevelListWithIList_1<__il::Gc<crate::System::Threading::Tasks::Task>>>,
        }
        methods {
            ctor fn New();
            inst fn SetCompleted();
            inst fn UnregisterCancellationCallback();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task+SetOnInvokeMres")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task/SetOnInvokeMres", feature = "System+Threading+Tasks+Task+SetOnInvokeMres")]
    class Task_SetOnInvokeMres: crate::System::Threading::ManualResetEventSlim {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        methods {
            inst fn Invoke(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_InvokeMayRunArbitraryCode() -> bool;
        }
    }
}
