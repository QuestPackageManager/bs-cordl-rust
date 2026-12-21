use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+HashCode")]
cordl_type! {
    #[il2cpp("System", "HashCode", feature = "System+HashCode")]
    struct HashCode {
        fields {
            pub _v1: u32,
            pub _v2: u32,
            pub _v3: u32,
            pub _v4: u32,
            pub _queue1: u32,
            pub _queue2: u32,
            pub _queue3: u32,
            pub _length: u32,
        }
        methods {
            inst fn Add_T0<T>(value: T) = "Add";
            inst fn Add_i32_1(value: i32) = "Add";
            static fn Combine_T1_T2_0<T1, T2>(value1: T1, value2: T2) -> i32 = "Combine";
            static fn Combine_T3_1<T1, T2, T3>(value1: T1, value2: T2, value3: T3) -> i32 = "Combine";
            static fn Combine_T3_T4_2<T1, T2, T3, T4>(value1: T1, value2: T2, value3: T3, value4: T4) -> i32 = "Combine";
            static fn Combine_T3_T4_T5_3<T1, T2, T3, T4, T5>(value1: T1, value2: T2, value3: T3, value4: T4, value5: T5) -> i32 = "Combine";
            static fn Combine_T3_T4_T5_T6_4<T1, T2, T3, T4, T5, T6>(value1: T1, value2: T2, value3: T3, value4: T4, value5: T5, value6: T6) -> i32 = "Combine";
            static fn Combine_T3_T4_T5_T6_T7_5<T1, T2, T3, T4, T5, T6, T7>(value1: T1, value2: T2, value3: T3, value4: T4, value5: T5, value6: T6, value7: T7) -> i32 = "Combine";
            static fn Combine_T3_T4_T5_T6_T7_T8_6<T1, T2, T3, T4, T5, T6, T7, T8>(value1: T1, value2: T2, value3: T3, value4: T4, value5: T5, value6: T6, value7: T7, value8: T8) -> i32 = "Combine";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GenerateGlobalSeed() -> u32;
            virtual(2) fn GetHashCode() -> i32;
            static fn Initialize(v1: __il::ByRefMut<u32>, v2: __il::ByRefMut<u32>, v3: __il::ByRefMut<u32>, v4: __il::ByRefMut<u32>);
            static fn MixEmptyState() -> u32;
            static fn MixFinal(hash: u32) -> u32;
            static fn MixState(v1: u32, v2: u32, v3: u32, v4: u32) -> u32;
            static fn QueueRound(hash: u32, queuedValue: u32) -> u32;
            static fn Rol(value: u32, count: i32) -> u32;
            static fn Round(hash: u32, input: u32) -> u32;
            inst fn ToHashCode() -> i32;
        }
    }
}
