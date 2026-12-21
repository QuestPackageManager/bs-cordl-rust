use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Interlocked")]
cordl_type! {
    #[il2cpp("System.Threading", "Interlocked", feature = "System+Threading+Interlocked")]
    class Interlocked: __il::Il2CppObject {
        methods {
            static fn Add_i32_0(location1: __il::ByRefMut<i32>, value: i32) -> i32 = "Add";
            static fn Add_i64_1(location1: __il::ByRefMut<i64>, value: i64) -> i64 = "Add";
            static fn CompareExchange_ByRefMut_ByRefMut_ByRefMut2(location1: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, comparand: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) = "CompareExchange";
            static fn CompareExchange_Il2CppObject_Il2CppObject3(location1: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, value: __il::Gc<__il::Il2CppObject>, comparand: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "CompareExchange";
            static fn CompareExchange_IntPtr_IntPtr6(location1: __il::ByRefMut<crate::System::IntPtr>, value: crate::System::IntPtr, comparand: crate::System::IntPtr) -> crate::System::IntPtr = "CompareExchange";
            static fn CompareExchange_T_T8<T>(location1: __il::ByRefMut<T>, value: T, comparand: T) -> T = "CompareExchange";
            static fn CompareExchange_f32_f32_4(location1: __il::ByRefMut<f32>, value: f32, comparand: f32) -> f32 = "CompareExchange";
            static fn CompareExchange_f64_f64_7(location1: __il::ByRefMut<f64>, value: f64, comparand: f64) -> f64 = "CompareExchange";
            static fn CompareExchange_i32_i32_0(location1: __il::ByRefMut<i32>, value: i32, comparand: i32) -> i32 = "CompareExchange";
            static fn CompareExchange_i32_i32_ByRefMut1(location1: __il::ByRefMut<i32>, value: i32, comparand: i32, succeeded: __il::ByRefMut<bool>) -> i32 = "CompareExchange";
            static fn CompareExchange_i64_i64_5(location1: __il::ByRefMut<i64>, value: i64, comparand: i64) -> i64 = "CompareExchange";
            static fn Decrement_ByRefMut0(location: __il::ByRefMut<i32>) -> i32 = "Decrement";
            static fn Decrement_ByRefMut1(location: __il::ByRefMut<i64>) -> i64 = "Decrement";
            static fn Exchange_ByRefMut_ByRefMut1(location1: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) = "Exchange";
            static fn Exchange_Il2CppObject2(location1: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "Exchange";
            static fn Exchange_IntPtr5(location1: __il::ByRefMut<crate::System::IntPtr>, value: crate::System::IntPtr) -> crate::System::IntPtr = "Exchange";
            static fn Exchange_T7<T>(location1: __il::ByRefMut<T>, value: T) -> T = "Exchange";
            static fn Exchange_f32_3(location1: __il::ByRefMut<f32>, value: f32) -> f32 = "Exchange";
            static fn Exchange_f64_6(location1: __il::ByRefMut<f64>, value: f64) -> f64 = "Exchange";
            static fn Exchange_i32_0(location1: __il::ByRefMut<i32>, value: i32) -> i32 = "Exchange";
            static fn Exchange_i64_4(location1: __il::ByRefMut<i64>, value: i64) -> i64 = "Exchange";
            static fn Increment_ByRefMut0(location: __il::ByRefMut<i32>) -> i32 = "Increment";
            static fn Increment_ByRefMut1(location: __il::ByRefMut<i64>) -> i64 = "Increment";
            static fn MemoryBarrier();
            static fn Read(location: __il::ByRefMut<i64>) -> i64;
        }
    }
}
