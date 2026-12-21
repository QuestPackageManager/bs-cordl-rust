use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ListChangedType")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ListChangedType")]
    enum ListChangedType: i32 {
        ItemAdded = 1i32,
        ItemChanged = 4i32,
        ItemDeleted = 2i32,
        ItemMoved = 3i32,
        PropertyDescriptorAdded = 5i32,
        PropertyDescriptorChanged = 7i32,
        PropertyDescriptorDeleted = 6i32,
        Reset = 0i32,
    }
}
