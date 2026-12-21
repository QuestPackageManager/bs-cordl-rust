use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IHealthCheckService")]
cordl_type! {
    #[il2cpp("", "IHealthCheckService", feature = "IHealthCheckService")]
    interface IHealthCheckService {
        implements {
            crate::GlobalNamespace::IPollable,
            crate::System::IDisposable,
        }
    }
}
