use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+InternalEncodingDataItem")]
cordl_type! {
    #[il2cpp("System.Globalization", "InternalEncodingDataItem", feature = "System+Globalization+InternalEncodingDataItem")]
    struct InternalEncodingDataItem {
        fields {
            pub webName: __il::Gc<__il::Il2CppString>,
            pub codePage: u16,
        }
    }
}
