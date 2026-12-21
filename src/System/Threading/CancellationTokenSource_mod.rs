use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationTokenSource")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationTokenSource", feature = "System+Threading+CancellationTokenSource")]
    class CancellationTokenSource: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _kernelEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub _registeredCallbacksLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::SparselyPopulatedArray_1<__il::Gc<crate::System::Threading::CancellationCallbackInfo>>>>>,
            pub _state: i32,
            pub _threadIDExecutingCallbacks: i32,
            pub _disposed: bool,
            pub _executingCallback: __il::Gc<crate::System::Threading::CancellationCallbackInfo>,
            pub _timer: __il::Gc<crate::System::Threading::Timer>,
        }
        types {
            #[cfg(feature = "System+Threading+CancellationTokenSource+Linked1CancellationTokenSource")]
            pub Linked1CancellationTokenSource = crate::System::Threading::CancellationTokenSource_Linked1CancellationTokenSource;
            #[cfg(feature = "System+Threading+CancellationTokenSource+Linked2CancellationTokenSource")]
            pub Linked2CancellationTokenSource = crate::System::Threading::CancellationTokenSource_Linked2CancellationTokenSource;
            #[cfg(feature = "System+Threading+CancellationTokenSource+LinkedNCancellationTokenSource")]
            pub LinkedNCancellationTokenSource = crate::System::Threading::CancellationTokenSource_LinkedNCancellationTokenSource;
        }
        methods {
            inst fn CancelAfter_TimeSpan0(delay: crate::System::TimeSpan) = "CancelAfter";
            inst fn CancelAfter_i32_1(millisecondsDelay: i32) = "CancelAfter";
            inst fn Cancel_0() = "Cancel";
            inst fn Cancel__cordl_bool1(throwOnFirstException: bool) = "Cancel";
            inst fn CancellationCallbackCoreWork(args: crate::System::Threading::CancellationCallbackCoreWorkArguments);
            inst fn CancellationCallbackCoreWork_OnSyncContext(obj: __il::Gc<__il::Il2CppObject>);
            static fn CreateLinkedTokenSource_CancellationToken1(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::CancellationTokenSource> = "CreateLinkedTokenSource";
            static fn CreateLinkedTokenSource_CancellationToken_CancellationToken0(token1: crate::System::Threading::CancellationToken, token2: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::CancellationTokenSource> = "CreateLinkedTokenSource";
            static fn CreateLinkedTokenSource_Il2CppArray2(tokens: __il::Gc<__il::Il2CppArray<crate::System::Threading::CancellationToken>>) -> __il::Gc<crate::System::Threading::CancellationTokenSource> = "CreateLinkedTokenSource";
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn ExecuteCallbackHandlers(throwOnFirstException: bool);
            inst fn InitializeWithTimer(millisecondsDelay: i32);
            inst fn InternalRegister(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, stateForCallback: __il::Gc<__il::Il2CppObject>, targetSyncContext: __il::Gc<crate::System::Threading::SynchronizationContext>, executionContext: __il::Gc<crate::System::Threading::ExecutionContext>) -> crate::System::Threading::CancellationTokenRegistration;
            ctor fn New_0();
            ctor fn New_TimeSpan1(delay: crate::System::TimeSpan);
            inst fn NotifyCancellation(throwOnFirstException: bool);
            inst fn ThrowIfDisposed();
            static fn ThrowObjectDisposedException();
            static fn TimerCallbackLogic(obj: __il::Gc<__il::Il2CppObject>);
            inst fn WaitForCallbackToComplete(callbackInfo: __il::Gc<crate::System::Threading::CancellationCallbackInfo>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TimeSpan1(delay: crate::System::TimeSpan) = ".ctor";
            inst fn get_ExecutingCallback() -> __il::Gc<crate::System::Threading::CancellationCallbackInfo>;
            inst fn get_IsCancellationCompleted() -> bool;
            inst fn get_IsCancellationRequested() -> bool;
            inst fn get_IsDisposed() -> bool;
            inst fn get_ThreadIDExecutingCallbacks() -> i32;
            inst fn get_Token() -> crate::System::Threading::CancellationToken;
            inst fn set_ThreadIDExecutingCallbacks(value: i32);
        }
    }
}
