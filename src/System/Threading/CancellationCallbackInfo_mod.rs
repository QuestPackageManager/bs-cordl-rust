use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationCallbackInfo")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationCallbackInfo", feature = "System+Threading+CancellationCallbackInfo")]
    class CancellationCallbackInfo: __il::Il2CppObject {
        fields {
            pub Callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub StateForCallback: __il::Gc<__il::Il2CppObject>,
            pub TargetExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub CancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        types {
            #[cfg(feature = "System+Threading+CancellationCallbackInfo+WithSyncContext")]
            pub WithSyncContext = crate::System::Threading::CancellationCallbackInfo_WithSyncContext;
        }
        methods {
            inst fn ExecuteCallback();
            static fn ExecutionContextCallback(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, stateForCallback: __il::Gc<__il::Il2CppObject>, targetExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>, cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, stateForCallback: __il::Gc<__il::Il2CppObject>, targetExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>, cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>) = ".ctor";
        }
    }
}
