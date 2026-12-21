use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationTokenRegistration")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationTokenRegistration", feature = "System+Threading+CancellationTokenRegistration")]
    struct CancellationTokenRegistration {
        implements {
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::System::Threading::CancellationTokenRegistration>,
        }
        fields {
            pub m_callbackInfo: __il::Gc<crate::System::Threading::CancellationCallbackInfo>,
            pub m_registrationInfo: crate::System::Threading::SparselyPopulatedArrayAddInfo_1<__il::Gc<crate::System::Threading::CancellationCallbackInfo>>,
        }
        methods {
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn Equals_CancellationTokenRegistration1(other: crate::System::Threading::CancellationTokenRegistration) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Unregister() -> bool;
            inst fn _ctor(callbackInfo: __il::Gc<crate::System::Threading::CancellationCallbackInfo>, registrationInfo: crate::System::Threading::SparselyPopulatedArrayAddInfo_1<__il::Gc<crate::System::Threading::CancellationCallbackInfo>>) = ".ctor";
        }
    }
}
