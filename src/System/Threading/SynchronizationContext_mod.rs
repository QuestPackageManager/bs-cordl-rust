use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SynchronizationContext")]
cordl_type! {
    #[il2cpp("System.Threading", "SynchronizationContext", feature = "System+Threading+SynchronizationContext")]
    class SynchronizationContext: __il::Il2CppObject {
        fields {
            pub _props: crate::System::Threading::SynchronizationContextProperties,
        }
        methods {
            virtual(9) fn CreateCopy() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            static fn GetThreadLocalContext() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            inst fn IsWaitNotificationRequired() -> bool;
            ctor fn New();
            virtual(7) fn OperationCompleted();
            virtual(6) fn OperationStarted();
            virtual(5) fn Post(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            virtual(4) fn Send(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            static fn SetSynchronizationContext(syncContext: __il::Gc<crate::System::Threading::SynchronizationContext>);
            virtual(8) fn Wait(waitHandles: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, waitAll: bool, millisecondsTimeout: i32) -> i32;
            static fn WaitHelper(waitHandles: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, waitAll: bool, millisecondsTimeout: i32) -> i32;
            inst fn _ctor() = ".ctor";
            static fn get_Current() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            static fn get_CurrentExplicit() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            static fn get_CurrentNoFlow() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
        }
    }
}
