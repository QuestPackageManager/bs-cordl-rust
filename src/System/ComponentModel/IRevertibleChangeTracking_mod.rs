use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IRevertibleChangeTracking")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IRevertibleChangeTracking", feature = "System+ComponentModel+IRevertibleChangeTracking")]
    interface IRevertibleChangeTracking {
        implements {
            crate::System::ComponentModel::IChangeTracking,
        }
        methods {
            virtual(0) fn RejectChanges();
        }
    }
}
