use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+NotifyCollectionChangedAction")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NotifyCollectionChangedAction")]
    enum NotifyCollectionChangedAction: i32 {
        Add = 0i32,
        Move = 3i32,
        Remove = 1i32,
        Replace = 2i32,
        Reset = 4i32,
    }
}
