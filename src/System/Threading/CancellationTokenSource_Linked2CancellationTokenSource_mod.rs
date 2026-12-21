use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Threading+CancellationTokenSource+Linked2CancellationTokenSource"
)]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationTokenSource/Linked2CancellationTokenSource", feature = "System+Threading+CancellationTokenSource+Linked2CancellationTokenSource")]
    class CancellationTokenSource_Linked2CancellationTokenSource: crate::System::Threading::CancellationTokenSource {
        fields {
            pub _reg1: crate::System::Threading::CancellationTokenRegistration,
            pub _reg2: crate::System::Threading::CancellationTokenRegistration,
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            ctor fn New(token1: crate::System::Threading::CancellationToken, token2: crate::System::Threading::CancellationToken);
            inst fn _ctor(token1: crate::System::Threading::CancellationToken, token2: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}
