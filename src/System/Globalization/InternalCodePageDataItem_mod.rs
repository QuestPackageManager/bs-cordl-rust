use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+InternalCodePageDataItem")]
cordl_type! {
    #[il2cpp("System.Globalization", "InternalCodePageDataItem", feature = "System+Globalization+InternalCodePageDataItem")]
    struct InternalCodePageDataItem {
        fields {
            pub codePage: u16,
            pub uiFamilyCodePage: u16,
            pub flags: u32,
            pub Names: __il::Gc<__il::Il2CppString>,
        }
    }
}
