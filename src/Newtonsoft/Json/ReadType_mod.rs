use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+ReadType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "ReadType")]
    enum ReadType: i32 {
        Read = 0i32,
        ReadAsBoolean = 9i32,
        ReadAsBytes = 3i32,
        ReadAsDateTime = 6i32,
        ReadAsDateTimeOffset = 7i32,
        ReadAsDecimal = 5i32,
        ReadAsDouble = 8i32,
        ReadAsInt32 = 1i32,
        ReadAsInt64 = 2i32,
        ReadAsString = 4i32,
    }
}
