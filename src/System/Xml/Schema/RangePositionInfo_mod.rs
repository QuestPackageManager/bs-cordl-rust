use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+RangePositionInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "RangePositionInfo", feature = "System+Xml+Schema+RangePositionInfo")]
    struct RangePositionInfo {
        fields {
            pub curpos: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub rangeCounters: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>,
        }
    }
}
