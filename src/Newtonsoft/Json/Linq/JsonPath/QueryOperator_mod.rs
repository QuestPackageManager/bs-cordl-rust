use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+QueryOperator")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "QueryOperator")]
    enum QueryOperator: i32 {
        And = 8i32,
        Equals = 1i32,
        Exists = 3i32,
        GreaterThan = 6i32,
        GreaterThanOrEquals = 7i32,
        LessThan = 4i32,
        LessThanOrEquals = 5i32,
        None = 0i32,
        NotEquals = 2i32,
        Or = 9i32,
        RegexEquals = 10i32,
        StrictEquals = 11i32,
        StrictNotEquals = 12i32,
    }
}
