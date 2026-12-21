use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IntrospectiveSortUtilities")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IntrospectiveSortUtilities", feature = "System+Collections+Generic+IntrospectiveSortUtilities")]
    class IntrospectiveSortUtilities: __il::Il2CppObject {
        methods {
            static fn FloorLog2PlusOne(n: i32) -> i32;
            static fn ThrowOrIgnoreBadComparer(comparer: __il::Gc<__il::Il2CppObject>);
        }
    }
}
