use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskFactory_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskFactory`1", feature = "System+Threading+Tasks+TaskFactory_1")]
    class TaskFactory_1<TResult>: __il::Il2CppObject {
        fields {
            pub m_defaultCancellationToken: crate::System::Threading::CancellationToken,
            pub m_defaultScheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>,
            pub m_defaultCreationOptions: crate::System::Threading::Tasks::TaskCreationOptions,
            pub m_defaultContinuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+TaskFactory_1+FromAsyncTrimPromise_1")]
            pub FromAsyncTrimPromise_1<TInstance> = crate::System::Threading::Tasks::TaskFactory_1_FromAsyncTrimPromise_1<TResult, TInstance>;
        }
        methods {
            static fn FromAsyncCoreLogic(iar: __il::Gc<crate::System::IAsyncResult>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, promise: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, requiresSynchronization: bool);
            static fn FromAsyncImpl_Func_3_Il2CppObject_TaskCreationOptions1(beginMethod: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsyncImpl";
            static fn FromAsyncImpl_Func_4_TArg1_Il2CppObject_TaskCreationOptions2<TArg1>(beginMethod: __il::Gc<crate::System::Func_4<TArg1, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsyncImpl";
            static fn FromAsyncImpl_Func_5_TArg1_TArg2_Il2CppObject_TaskCreationOptions3<TArg1, TArg2>(beginMethod: __il::Gc<crate::System::Func_5<TArg1, TArg2, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, arg2: TArg2, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsyncImpl";
            static fn FromAsyncImpl_Func_6_TArg1_TArg2_TArg3_Il2CppObject_TaskCreationOptions4<TArg1, TArg2, TArg3>(beginMethod: __il::Gc<crate::System::Func_6<TArg1, TArg2, TArg3, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, arg1: TArg1, arg2: TArg2, arg3: TArg3, state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsyncImpl";
            static fn FromAsyncImpl_IAsyncResult_TaskCreationOptions_TaskScheduler0(asyncResult: __il::Gc<crate::System::IAsyncResult>, endFunction: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, endAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::IAsyncResult>>>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsyncImpl";
            static fn FromAsyncTrim<TInstance, TArgs>(thisRef: TInstance, args: TArgs, beginMethod: __il::Gc<crate::System::Func_5<TInstance, TArgs, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Func_3<TInstance, __il::Gc<crate::System::IAsyncResult>, TResult>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            inst fn FromAsync_Func_3_Il2CppObject0(beginMethod: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsync";
            inst fn FromAsync_Func_4_TArg1_Il2CppObject1<TArg1>(beginMethod: __il::Gc<crate::System::Func_4<TArg1, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, arg1: TArg1, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsync";
            inst fn FromAsync_Func_6_TArg1_TArg2_TArg3_Il2CppObject2<TArg1, TArg2, TArg3>(beginMethod: __il::Gc<crate::System::Func_6<TArg1, TArg2, TArg3, __il::Gc<crate::System::AsyncCallback>, __il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::IAsyncResult>>>, endMethod: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IAsyncResult>, TResult>>, arg1: TArg1, arg2: TArg2, arg3: TArg3, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>> = "FromAsync";
            ctor fn New_0();
            ctor fn New_CancellationToken_TaskCreationOptions_TaskContinuationOptions_TaskScheduler1(cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            inst fn StartNew(function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, TResult>>, state: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CancellationToken_TaskCreationOptions_TaskContinuationOptions_TaskScheduler1(cancellationToken: crate::System::Threading::CancellationToken, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions, continuationOptions: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Threading::Tasks::Task_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskFactory_1+FromAsyncTrimPromise_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskFactory`1/FromAsyncTrimPromise`1", feature = "System+Threading+Tasks+TaskFactory_1+FromAsyncTrimPromise_1")]
    class TaskFactory_1_FromAsyncTrimPromise_1<TResult, TInstance>: crate::System::Threading::Tasks::Task_1<TResult>, parent_fields = 0x50 {
        __cordl_parent_m_result: TResult,
    } {
        fields {
            pub m_thisRef: TInstance,
            pub m_endMethod: __il::Gc<crate::System::Func_3<TInstance, __il::Gc<crate::System::IAsyncResult>, TResult>>,
        }
        methods {
            inst fn Complete(thisRef: TInstance, endMethod: __il::Gc<crate::System::Func_3<TInstance, __il::Gc<crate::System::IAsyncResult>, TResult>>, asyncResult: __il::Gc<crate::System::IAsyncResult>, requiresSynchronization: bool);
            static fn CompleteFromAsyncResult(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New(thisRef: TInstance, endMethod: __il::Gc<crate::System::Func_3<TInstance, __il::Gc<crate::System::IAsyncResult>, TResult>>);
            inst fn _ctor(thisRef: TInstance, endMethod: __il::Gc<crate::System::Func_3<TInstance, __il::Gc<crate::System::IAsyncResult>, TResult>>) = ".ctor";
        }
    }
}
