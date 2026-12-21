use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BitArray8")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BitArray8", feature = "UnityEngine+Rendering+BitArray8")]
    struct BitArray8 {
        implements {
            crate::UnityEngine::Rendering::IBitArray,
        }
        fields {
            pub data: u8,
        }
        methods {
            inst fn BitAnd(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            inst fn BitNot() -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            inst fn BitOr(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_IEnumerable_1_1(bitIndexTrue: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u32>>) = ".ctor";
            inst fn _ctor_u8_0(initValue: u8) = ".ctor";
            inst fn get_Item(index: u32) -> bool;
            inst fn get_allFalse() -> bool;
            inst fn get_allTrue() -> bool;
            inst fn get_capacity() -> u32;
            inst fn get_humanizedData() -> __il::Gc<__il::Il2CppString>;
            static fn op_BitwiseAnd(a: crate::UnityEngine::Rendering::BitArray8, b: crate::UnityEngine::Rendering::BitArray8) -> crate::UnityEngine::Rendering::BitArray8;
            static fn op_BitwiseOr(a: crate::UnityEngine::Rendering::BitArray8, b: crate::UnityEngine::Rendering::BitArray8) -> crate::UnityEngine::Rendering::BitArray8;
            static fn op_Equality(a: crate::UnityEngine::Rendering::BitArray8, b: crate::UnityEngine::Rendering::BitArray8) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::Rendering::BitArray8, b: crate::UnityEngine::Rendering::BitArray8) -> bool;
            static fn op_OnesComplement(a: crate::UnityEngine::Rendering::BitArray8) -> crate::UnityEngine::Rendering::BitArray8;
            inst fn set_Item(index: u32, value: bool);
        }
    }
}
