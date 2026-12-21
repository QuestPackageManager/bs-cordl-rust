use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Threading+CancellationTokenSource+LinkedNCancellationTokenSource"
)]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationTokenSource/LinkedNCancellationTokenSource", feature = "System+Threading+CancellationTokenSource+LinkedNCancellationTokenSource")]
    class CancellationTokenSource_LinkedNCancellationTokenSource: crate::System::Threading::CancellationTokenSource {
        fields {
            pub _linkingRegistrations: __il::Gc<__il::Il2CppArray<crate::System::Threading::CancellationTokenRegistration>>,
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            ctor fn New(tokens: __il::Gc<__il::Il2CppArray<crate::System::Threading::CancellationToken>>);
            inst fn _ctor(tokens: __il::Gc<__il::Il2CppArray<crate::System::Threading::CancellationToken>>) = ".ctor";
        }
    }
}
