use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlOutputMethod")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlOutputMethod")]
    enum XmlOutputMethod: i32 {
        AutoDetect = 3i32,
        Html = 1i32,
        Text = 2i32,
        Xml = 0i32,
    }
}
