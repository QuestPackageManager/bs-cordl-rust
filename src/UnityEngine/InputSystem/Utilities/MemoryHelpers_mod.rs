use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+MemoryHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "MemoryHelpers", feature = "UnityEngine+InputSystem+Utilities+MemoryHelpers")]
    class MemoryHelpers: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+MemoryHelpers+BitRegion")]
            pub BitRegion = crate::UnityEngine::InputSystem::Utilities::MemoryHelpers_BitRegion;
        }
        methods {
            static fn AlignNatural(offset: u32, sizeInBytes: u32) -> u32;
            static fn Compare(ptr1: __il::Gc<__il::Il2CppObject>, ptr2: __il::Gc<__il::Il2CppObject>, region: crate::UnityEngine::InputSystem::Utilities::MemoryHelpers_BitRegion) -> bool;
            static fn ComputeFollowingByteOffset(byteOffset: u32, sizeInBits: u32) -> u32;
            static fn MemCmpBitRegion(ptr1: __il::Gc<__il::Il2CppObject>, ptr2: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32, mask: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn MemCpyBitRegion(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32);
            static fn MemCpyMasked(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, numBytes: i32, mask: __il::Gc<__il::Il2CppObject>);
            static fn MemSet(destination: __il::Gc<__il::Il2CppObject>, numBytes: i32, value: u8);
            static fn ReadExcessKMultipleBitsAsInt(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32) -> i32;
            static fn ReadMultipleBitsAsNormalizedUInt(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32) -> f32;
            static fn ReadMultipleBitsAsUInt(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32) -> u32;
            static fn ReadSingleBit(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32) -> bool;
            static fn ReadTwosComplementMultipleBitsAsInt(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32) -> i32;
            static fn SetBitsInBuffer(buffer: __il::Gc<__il::Il2CppObject>, byteOffset: i32, bitOffset: i32, sizeInBits: i32, value: bool);
            static fn Swap<TValue>(a: __il::ByRefMut<TValue>, b: __il::ByRefMut<TValue>);
            static fn WriteIntAsExcessKMultipleBits(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32, value: i32);
            static fn WriteIntAsTwosComplementMultipleBits(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32, value: i32);
            static fn WriteNormalizedUIntAsMultipleBits(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32, value: f32);
            static fn WriteSingleBit(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, value: bool);
            static fn WriteUIntAsMultipleBits(ptr: __il::Gc<__il::Il2CppObject>, bitOffset: u32, bitCount: u32, value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+MemoryHelpers+BitRegion")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "MemoryHelpers/BitRegion", feature = "UnityEngine+InputSystem+Utilities+MemoryHelpers+BitRegion")]
    struct MemoryHelpers_BitRegion {
        fields {
            pub bitOffset: u32,
            pub sizeInBits: u32,
        }
        methods {
            inst fn Overlap(other: crate::UnityEngine::InputSystem::Utilities::MemoryHelpers_BitRegion) -> crate::UnityEngine::InputSystem::Utilities::MemoryHelpers_BitRegion;
            inst fn _ctor_u32_1(byteOffset: u32, bitOffset: u32, sizeInBits: u32) = ".ctor";
            inst fn _ctor_u32_u32_0(bitOffset: u32, sizeInBits: u32) = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
