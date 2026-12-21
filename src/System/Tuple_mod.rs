use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Tuple")]
cordl_type! {
    #[il2cpp("System", "Tuple", feature = "System+Tuple")]
    class Tuple: __il::Il2CppObject {
        methods {
            static fn CombineHashCodes_i32_1(h1: i32, h2: i32, h3: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_0(h1: i32, h2: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_2(h1: i32, h2: i32, h3: i32, h4: i32) -> i32 = "CombineHashCodes";
            static fn Create_T1_T2_0<T1, T2>(item1: T1, item2: T2) -> __il::Gc<crate::System::Tuple_2<T1, T2>> = "Create";
            static fn Create_T3_1<T1, T2, T3>(item1: T1, item2: T2, item3: T3) -> __il::Gc<crate::System::Tuple_3<T1, T2, T3>> = "Create";
            static fn Create_T3_T4_2<T1, T2, T3, T4>(item1: T1, item2: T2, item3: T3, item4: T4) -> __il::Gc<crate::System::Tuple_4<T1, T2, T3, T4>> = "Create";
        }
    }
}
