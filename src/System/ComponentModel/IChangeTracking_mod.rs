use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IChangeTracking")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IChangeTracking", feature = "System+ComponentModel+IChangeTracking")]
    interface IChangeTracking, contract = IChangeTracking_Methods {
        methods {
            virtual(1) fn AcceptChanges();
            virtual(0) fn get_IsChanged() -> bool;
        }
    }
}
