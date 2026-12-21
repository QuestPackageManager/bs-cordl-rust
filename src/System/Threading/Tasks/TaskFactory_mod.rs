use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskFactory")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskFactory", feature = "System+Threading+Tasks+TaskFactory")]
    class TaskFactory: __il::Il2CppObject {
        fields {
            pub m_defaultCancellationToken: crate::System::Threading::CancellationToken,
            pub m_defaultScheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>,
            pub m_defaultCreationOptions: crate::System::Threading::Tasks::TaskCreationOptions,
            pub m_defaultContinuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+TaskFactory+CompleteOnInvokePromise")]
            pub CompleteOnInvokePromise = crate::System::Threading::Tasks::TaskFactory_CompleteOnInvokePromise;
        }
        methods {
            static fn CheckCreationOptions(creationOptions: crate::System::Threading::Tasks::TaskCreationOptions);
            static fn CheckFromAsyncOptions(creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, hasBeginMethod: bool);
            static fn CheckMultiTaskContinuationOptions(continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions);
            static fn CommonCWAnyLogic(tasks: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task>>>;
            inst fn FromAsync_Func_4_TArg1_Il2CppObject2<TArg1>(beginMethod: __il::Gc<crate::System::Func_4<TArg1, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            inst fn FromAsync_Func_4_TArg1_Il2CppObject_TaskCreationOptions3<TArg1>(beginMethod: __il::Gc<crate::System::Func_4<TArg1, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            inst fn FromAsync_Func_5_TArg1_TArg2_Il2CppObject4<TArg1, TArg2>(beginMethod: __il::Gc<crate::System::Func_5<TArg1, TArg2, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, arg2: TArg2, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            inst fn FromAsync_Func_5_TArg1_TArg2_Il2CppObject_TaskCreationOptions5<TArg1, TArg2>(beginMethod: __il::Gc<crate::System::Func_5<TArg1, TArg2, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, arg2: TArg2, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            inst fn FromAsync_IAsyncResult0(asyncResult: __il::Gc<crate::System::IAsyncResult>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            inst fn FromAsync_IAsyncResult_TaskCreationOptions_TaskScheduler1(asyncResult: __il::Gc<crate::System::IAsyncResult>, endMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromAsync";
            ctor fn New_0();
            ctor fn New_CancellationToken_TaskCreationOptions_TaskContinuationOptions_TaskScheduler1(cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            inst fn StartNew_Action_1_Il2CppObject_CancellationToken_TaskCreationOptions_TaskScheduler1(action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "StartNew";
            inst fn StartNew_Action_CancellationToken_TaskCreationOptions_TaskScheduler0(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "StartNew";
            inst fn StartNew_Func_1_CancellationToken_TaskCreationOptions_TaskScheduler2<TResult>(function: __il::Gc<crate::System::Func_1<TResult>>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "StartNew";
            inst fn StartNew_Func_2_Il2CppObject_CancellationToken_TaskCreationOptions_TaskScheduler3<TResult>(function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, TResult>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "StartNew";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CancellationToken_TaskCreationOptions_TaskContinuationOptions_TaskScheduler1(cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
            inst fn get_DefaultScheduler() -> __il::Gc<crate::System::Threading::Tasks::TaskScheduler>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskFactory+CompleteOnInvokePromise")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskFactory/CompleteOnInvokePromise", feature = "System+Threading+Tasks+TaskFactory+CompleteOnInvokePromise")]
    class TaskFactory_CompleteOnInvokePromise: crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Threading::Tasks::Task>> {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        fields {
            pub _tasks: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Threading::Tasks::Task>>>,
        }
        methods {
            inst fn Invoke(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            ctor fn New(tasks: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Threading::Tasks::Task>>>);
            inst fn _ctor(tasks: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) = ".ctor";
            inst fn get_InvokeMayRunArbitraryCode() -> bool;
        }
    }
}
