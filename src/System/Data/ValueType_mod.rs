use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ValueType")]
cordl_type! {
    #[il2cpp("System.Data", "ValueType")]
    enum ValueType: i32 {
        Bool = 1i32,
        Date = 7i32,
        Decimal = 5i32,
        Float = 4i32,
        Null = 0i32,
        Numeric = 2i32,
        Object = 6i32,
        Str = 3i32,
        Unknown = -1i32,
    }
}
