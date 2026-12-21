use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Threading+CancellationTokenSource+Linked1CancellationTokenSource"
)]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationTokenSource/Linked1CancellationTokenSource", feature = "System+Threading+CancellationTokenSource+Linked1CancellationTokenSource")]
    class CancellationTokenSource_Linked1CancellationTokenSource: crate::System::Threading::CancellationTokenSource {
        fields {
            pub _reg1: crate::System::Threading::CancellationTokenRegistration,
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            ctor fn New(token1: crate::System::Threading::CancellationToken);
            inst fn _ctor(token1: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}
