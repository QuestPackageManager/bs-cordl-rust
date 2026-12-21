use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+AssumeRangeAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "AssumeRangeAttribute", feature = "Unity+Burst+CompilerServices+AssumeRangeAttribute")]
    class AssumeRangeAttribute: crate::System::Attribute {
        methods {
            ctor fn New_i64_i64_0(min: i64, max: i64);
            ctor fn New_u64_u64_1(min: u64, max: u64);
            inst fn _ctor_i64_i64_0(min: i64, max: i64) = ".ctor";
            inst fn _ctor_u64_u64_1(min: u64, max: u64) = ".ctor";
        }
    }
}
