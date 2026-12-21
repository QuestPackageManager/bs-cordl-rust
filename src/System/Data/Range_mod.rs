use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Range")]
cordl_type! {
    #[il2cpp("System.Data", "Range", feature = "System+Data+Range")]
    struct Range {
        fields {
            pub _min: i32,
            pub _max: i32,
            pub _isNotNull: bool,
        }
        methods {
            inst fn CheckNull();
            inst fn _ctor(min: i32, max: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsNull() -> bool;
            inst fn get_Min() -> i32;
        }
    }
}
