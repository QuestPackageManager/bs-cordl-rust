use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+MathUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "MathUtils", feature = "Newtonsoft+Json+Utilities+MathUtils")]
    class MathUtils: __il::Il2CppObject {
        methods {
            static fn ApproxEquals(d1: f64, d2: f64) -> bool;
            static fn IntLength(i: u64) -> i32;
            static fn IntToHex(n: i32) -> __il::Il2CppChar;
            static fn Max_Nullable_1_Nullable_1_0(val1: crate::System::Nullable_1<i32>, val2: crate::System::Nullable_1<i32>) -> crate::System::Nullable_1<i32> = "Max";
            static fn Max_Nullable_1_Nullable_1_1(val1: crate::System::Nullable_1<f64>, val2: crate::System::Nullable_1<f64>) -> crate::System::Nullable_1<f64> = "Max";
            static fn Min(val1: crate::System::Nullable_1<i32>, val2: crate::System::Nullable_1<i32>) -> crate::System::Nullable_1<i32>;
        }
    }
}
