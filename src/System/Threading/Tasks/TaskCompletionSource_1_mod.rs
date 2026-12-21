use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskCompletionSource_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskCompletionSource`1", feature = "System+Threading+Tasks+TaskCompletionSource_1")]
    class TaskCompletionSource_1<TResult>: __il::Il2CppObject {
        fields {
            pub _task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppObject2(state: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject_TaskCreationOptions3(state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions);
            ctor fn New_TaskCreationOptions1(creationOptions: crate::System::Threading::Tasks::TaskCreationOptions);
            inst fn SetCanceled();
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult(result: TResult);
            inst fn SpinUntilCompleted();
            inst fn TrySetCanceled_0() -> bool = "TrySetCanceled";
            inst fn TrySetCanceled_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> bool = "TrySetCanceled";
            inst fn TrySetException(exception: __il::Gc<crate::System::Exception>) -> bool;
            inst fn TrySetResult(result: TResult) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject2(state: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_TaskCreationOptions3(state: __il::Gc<__il::Il2CppObject>, creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) = ".ctor";
            inst fn _ctor_TaskCreationOptions1(creationOptions: crate::System::Threading::Tasks::TaskCreationOptions) = ".ctor";
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
        }
    }
}
