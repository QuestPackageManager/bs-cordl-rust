use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebCompletionSource_1")]
cordl_type! {
    #[il2cpp("System.Net", "WebCompletionSource`1", feature = "System+Net+WebCompletionSource_1")]
    class WebCompletionSource_1<T>: __il::Il2CppObject {
        fields {
            pub completion: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<__il::Gc<crate::System::Net::WebCompletionSource_1_Result<T>>>>,
            pub currentResult: __il::Gc<crate::System::Net::WebCompletionSource_1_Result<T>>,
        }
        types {
            #[cfg(feature = "System+Net+WebCompletionSource_1+Result")]
            pub Result = crate::System::Net::WebCompletionSource_1_Result<T>;
            #[cfg(feature = "System+Net+WebCompletionSource_1+Status")]
            pub Status = crate::System::Net::WebCompletionSource_1_Status<T>;
        }
        methods {
            ctor fn New(runAsync: bool);
            inst fn ThrowOnError();
            inst fn TrySetCanceled_0() -> bool = "TrySetCanceled";
            inst fn TrySetCanceled_OperationCanceledException1(error: __il::Gc<crate::System::OperationCanceledException>) -> bool = "TrySetCanceled";
            inst fn TrySetCompleted_1() -> bool = "TrySetCompleted";
            inst fn TrySetCompleted_T0(argument: T) -> bool = "TrySetCompleted";
            inst fn TrySetException(error: __il::Gc<crate::System::Exception>) -> bool;
            inst fn WaitForCompletion() -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            inst fn _ctor(runAsync: bool) = ".ctor";
            inst fn get_CurrentResult() -> __il::Gc<crate::System::Net::WebCompletionSource_1_Result<T>>;
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+WebCompletionSource_1+Result")]
cordl_type! {
    #[il2cpp("System.Net", "WebCompletionSource`1/Result", feature = "System+Net+WebCompletionSource_1+Result")]
    class WebCompletionSource_1_Result<T>: __il::Il2CppObject {
        fields {
            pub _Status_k__BackingField: crate::System::Net::WebCompletionSource_1_Status<T>,
            pub _Error_k__BackingField: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub _Argument_k__BackingField: T,
        }
        methods {
            ctor fn New_T0(argument: T);
            ctor fn New_WebCompletionSource_1_Status_ExceptionDispatchInfo1(state: crate::System::Net::WebCompletionSource_1_Status<T>, error: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>);
            inst fn _ctor_T0(argument: T) = ".ctor";
            inst fn _ctor_WebCompletionSource_1_Status_ExceptionDispatchInfo1(state: crate::System::Net::WebCompletionSource_1_Status<T>, error: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>) = ".ctor";
            inst fn get_Argument() -> T;
            inst fn get_Error() -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn get_Status() -> crate::System::Net::WebCompletionSource_1_Status<T>;
            inst fn get_Success() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+WebCompletionSource_1+Status")]
cordl_type! {
    #[il2cpp("System.Net", "WebCompletionSource`1/Status")]
    enum WebCompletionSource_1_Status<T>: i32 {
        Canceled = 2i32,
        Completed = 1i32,
        Faulted = 3i32,
        Running = 0i32,
    }
}
