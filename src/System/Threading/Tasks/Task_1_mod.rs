use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task`1", feature = "System+Threading+Tasks+Task_1")]
    class Task_1<TResult>: crate::System::Threading::Tasks::Task {
        fields {
            pub m_result: TResult,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+Task_1+TaskWhenAnyCast")]
            pub TaskWhenAnyCast = crate::System::Threading::Tasks::Task_1_TaskWhenAnyCast<TResult>;
        }
        methods {
            inst fn ConfigureAwait(continueOnCapturedContext: bool) -> crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_1<TResult>;
            inst fn ContinueWith_Action_1_0(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_1_CancellationToken_TaskContinuationOptions_TaskScheduler2(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_1_TaskScheduler1(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Action_1_TaskScheduler_CancellationToken_TaskContinuationOptions3(continuationAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>>>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ContinueWith";
            inst fn ContinueWith_Func_2_4<TNewResult>(continuationFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, TNewResult>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TNewResult>> = "ContinueWith";
            inst fn ContinueWith_Func_2_CancellationToken_TaskContinuationOptions_TaskScheduler6<TNewResult>(continuationFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, TNewResult>>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TNewResult>> = "ContinueWith";
            inst fn ContinueWith_Func_2_TaskContinuationOptions5<TNewResult>(continuationFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, TNewResult>>, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TNewResult>> = "ContinueWith";
            inst fn ContinueWith_Func_2_TaskScheduler_CancellationToken_TaskContinuationOptions7<TNewResult>(continuationFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, TNewResult>>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, cancellationToken: crate::System::Threading::CancellationToken, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TNewResult>> = "ContinueWith";
            inst fn DangerousSetResult(result: TResult);
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<TResult>;
            inst fn GetResultCore(waitCompletionNotification: bool) -> TResult;
            virtual(13) fn InnerInvoke();
            ctor fn New_0();
            ctor fn New_Delegate_Il2CppObject_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler7(valueSelector: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            ctor fn New_Func_1_CancellationToken4(function: __il::Gc<crate::System::Func_1<TResult>>, cancellationToken: crate::System::Threading::CancellationToken);
            ctor fn New_Func_1_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler6(valueSelector: __il::Gc<crate::System::Func_1<TResult>>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            ctor fn New_Func_2_Il2CppObject_CancellationToken_TaskCreationOptions5(function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, TResult>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions);
            ctor fn New_Il2CppObject_TaskCreationOptions1(state: __il::Gc<__il::Il2CppObject>, options: crate::System::Threading::Tasks::TaskCreationOptions);
            ctor fn New_TResult2(result: TResult);
            ctor fn New__cordl_bool_TResult_TaskCreationOptions_CancellationToken3(canceled: bool, result: TResult, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, ct: crate::System::Threading::CancellationToken);
            static fn StartNew_Func_1_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler0(parent: __il::Gc<crate::System::Threading::Tasks::Task>, function: __il::Gc<crate::System::Func_1<TResult>>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "StartNew";
            static fn StartNew_Func_2_Il2CppObject_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler1(parent: __il::Gc<crate::System::Threading::Tasks::Task>, function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, TResult>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "StartNew";
            inst fn TrySetResult(result: TResult) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Delegate_Il2CppObject_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler7(valueSelector: __il::Gc<crate::System::Delegate>, state: __il::Gc<__il::Il2CppObject>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
            inst fn _ctor_Func_1_CancellationToken4(function: __il::Gc<crate::System::Func_1<TResult>>, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn _ctor_Func_1_Task_CancellationToken_TaskCreationOptions_InternalTaskOptions_TaskScheduler6(valueSelector: __il::Gc<crate::System::Func_1<TResult>>, parent: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, internalOptions: crate::System::Threading::Tasks::InternalTaskOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
            inst fn _ctor_Func_2_Il2CppObject_CancellationToken_TaskCreationOptions5(function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, TResult>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) = ".ctor";
            inst fn _ctor_Il2CppObject_TaskCreationOptions1(state: __il::Gc<__il::Il2CppObject>, options: crate::System::Threading::Tasks::TaskCreationOptions) = ".ctor";
            inst fn _ctor_TResult2(result: TResult) = ".ctor";
            inst fn _ctor__cordl_bool_TResult_TaskCreationOptions_CancellationToken3(canceled: bool, result: TResult, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, ct: crate::System::Threading::CancellationToken) = ".ctor";
            static fn get_Factory() -> __il::Gc<crate::System::Threading::Tasks::TaskFactory_1<TResult>>;
            inst fn get_Result() -> TResult;
            inst fn get_ResultOnSuccess() -> TResult;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task_1+TaskWhenAnyCast")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task`1/TaskWhenAnyCast", feature = "System+Threading+Tasks+Task_1+TaskWhenAnyCast")]
    class Task_1_TaskWhenAnyCast<TResult>: __il::Il2CppObject {}
}
