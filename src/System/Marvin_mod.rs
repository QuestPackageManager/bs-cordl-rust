use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Marvin")]
cordl_type! {
    #[il2cpp("System", "Marvin", feature = "System+Marvin")]
    class Marvin: __il::Il2CppObject {
        methods {
            static fn Block(rp0: __il::ByRefMut<u32>, rp1: __il::ByRefMut<u32>);
            static fn ComputeHash32_ByRefMut_i32_u64_1(data: __il::ByRefMut<u8>, count: i32, seed: u64) -> i32 = "ComputeHash32";
            static fn ComputeHash32_ReadOnlySpan_1_u64_0(data: crate::System::ReadOnlySpan_1<u8>, seed: u64) -> i32 = "ComputeHash32";
            static fn GenerateSeed() -> u64;
            static fn _rotl(value: u32, shift: i32) -> u32;
            static fn get_DefaultSeed() -> u64;
        }
    }
}
