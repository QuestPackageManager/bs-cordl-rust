use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Random")]
cordl_type! {
    #[il2cpp("System", "Random", feature = "System+Random")]
    class Random: __il::Il2CppObject {
        fields {
            pub _inext: i32,
            pub _inextp: i32,
            pub _seedArray: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            static fn GenerateGlobalSeed() -> i32;
            static fn GenerateSeed() -> i32;
            inst fn GetSampleForLargeRange() -> f64;
            inst fn InternalSample() -> i32;
            ctor fn New_0();
            ctor fn New_i32_1(Seed: i32);
            virtual(9) fn NextBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(8) fn NextDouble() -> f64;
            virtual(5) fn Next_0() -> i32 = "Next";
            virtual(7) fn Next_i32_2(maxValue: i32) -> i32 = "Next";
            virtual(6) fn Next_i32_i32_1(minValue: i32, maxValue: i32) -> i32 = "Next";
            virtual(4) fn Sample() -> f64;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(Seed: i32) = ".ctor";
        }
    }
}
