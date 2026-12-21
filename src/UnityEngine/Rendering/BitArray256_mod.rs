use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BitArray256")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BitArray256", feature = "UnityEngine+Rendering+BitArray256")]
    struct BitArray256 {
        implements {
            crate::UnityEngine::Rendering::IBitArray,
        }
        fields {
            pub data1: u64,
            pub data2: u64,
            pub data3: u64,
            pub data4: u64,
        }
        methods {
            inst fn BitAnd(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            inst fn BitNot() -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            inst fn BitOr(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_IEnumerable_1_1(bitIndexTrue: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u32>>) = ".ctor";
            inst fn _ctor_u64_u64_u64_u64_0(initValue1: u64, initValue2: u64, initValue3: u64, initValue4: u64) = ".ctor";
            inst fn get_Item(index: u32) -> bool;
            inst fn get_allFalse() -> bool;
            inst fn get_allTrue() -> bool;
            inst fn get_capacity() -> u32;
            inst fn get_humanizedData() -> __il::Gc<__il::Il2CppString>;
            static fn op_BitwiseAnd(a: crate::UnityEngine::Rendering::BitArray256, b: crate::UnityEngine::Rendering::BitArray256) -> crate::UnityEngine::Rendering::BitArray256;
            static fn op_BitwiseOr(a: crate::UnityEngine::Rendering::BitArray256, b: crate::UnityEngine::Rendering::BitArray256) -> crate::UnityEngine::Rendering::BitArray256;
            static fn op_Equality(a: crate::UnityEngine::Rendering::BitArray256, b: crate::UnityEngine::Rendering::BitArray256) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::Rendering::BitArray256, b: crate::UnityEngine::Rendering::BitArray256) -> bool;
            static fn op_OnesComplement(a: crate::UnityEngine::Rendering::BitArray256) -> crate::UnityEngine::Rendering::BitArray256;
            inst fn set_Item(index: u32, value: bool);
        }
    }
}
