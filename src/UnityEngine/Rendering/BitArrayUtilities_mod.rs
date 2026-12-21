use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BitArrayUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BitArrayUtilities", feature = "UnityEngine+Rendering+BitArrayUtilities")]
    class BitArrayUtilities: __il::Il2CppObject {
        methods {
            static fn Get128(index: u32, data1: u64, data2: u64) -> bool;
            static fn Get16(index: u32, data: u16) -> bool;
            static fn Get256(index: u32, data1: u64, data2: u64, data3: u64, data4: u64) -> bool;
            static fn Get32(index: u32, data: u32) -> bool;
            static fn Get64(index: u32, data: u64) -> bool;
            static fn Get8(index: u32, data: u8) -> bool;
            static fn Set128(index: u32, data1: __il::ByRefMut<u64>, data2: __il::ByRefMut<u64>, value: bool);
            static fn Set16(index: u32, data: __il::ByRefMut<u16>, value: bool);
            static fn Set256(index: u32, data1: __il::ByRefMut<u64>, data2: __il::ByRefMut<u64>, data3: __il::ByRefMut<u64>, data4: __il::ByRefMut<u64>, value: bool);
            static fn Set32(index: u32, data: __il::ByRefMut<u32>, value: bool);
            static fn Set64(index: u32, data: __il::ByRefMut<u64>, value: bool);
            static fn Set8(index: u32, data: __il::ByRefMut<u8>, value: bool);
        }
    }
}
