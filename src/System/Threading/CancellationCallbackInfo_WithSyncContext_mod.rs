use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationCallbackInfo+WithSyncContext")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationCallbackInfo/WithSyncContext", feature = "System+Threading+CancellationCallbackInfo+WithSyncContext")]
    class CancellationCallbackInfo_WithSyncContext: crate::System::Threading::CancellationCallbackInfo {
        fields {
            pub TargetSyncContext: __il::Gc<crate::System::Threading::SynchronizationContext>,
        }
        methods {
            ctor fn New(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, stateForCallback: __il::Gc<__il::Il2CppObject>, targetExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>, cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>, targetSyncContext: __il::Gc<crate::System::Threading::SynchronizationContext>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, stateForCallback: __il::Gc<__il::Il2CppObject>, targetExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>, cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>, targetSyncContext: __il::Gc<crate::System::Threading::SynchronizationContext>) = ".ctor";
        }
    }
}
