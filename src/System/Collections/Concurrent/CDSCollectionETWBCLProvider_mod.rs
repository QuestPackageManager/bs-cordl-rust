use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+CDSCollectionETWBCLProvider")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "CDSCollectionETWBCLProvider", feature = "System+Collections+Concurrent+CDSCollectionETWBCLProvider")]
    class CDSCollectionETWBCLProvider: crate::System::Diagnostics::Tracing::EventSource {
        methods {
            inst fn ConcurrentDictionary_AcquiringAllLocks(numOfBuckets: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
