use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+WriteState")]
cordl_type! {
    #[il2cpp("System.Xml", "WriteState")]
    enum WriteState: i32 {
        Attribute = 3i32,
        Closed = 5i32,
        Content = 4i32,
        Element = 2i32,
        Error = 6i32,
        Prolog = 1i32,
        Start = 0i32,
    }
}
