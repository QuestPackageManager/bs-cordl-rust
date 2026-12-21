use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+ObjectAceFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "ObjectAceFlags")]
    enum ObjectAceFlags: i32 {
        InheritedObjectAceTypePresent = 2i32,
        None = 0i32,
        ObjectAceTypePresent = 1i32,
    }
}
