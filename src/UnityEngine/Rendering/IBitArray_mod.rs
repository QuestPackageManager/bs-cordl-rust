use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IBitArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IBitArray", feature = "UnityEngine+Rendering+IBitArray")]
    interface IBitArray, contract = IBitArray_Methods {
        methods {
            virtual(6) fn BitAnd(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            virtual(8) fn BitNot() -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            virtual(7) fn BitOr(other: __il::Gc<crate::UnityEngine::Rendering::IBitArray>) -> __il::Gc<crate::UnityEngine::Rendering::IBitArray>;
            virtual(3) fn get_Item(index: u32) -> bool;
            virtual(1) fn get_allFalse() -> bool;
            virtual(2) fn get_allTrue() -> bool;
            virtual(0) fn get_capacity() -> u32;
            virtual(5) fn get_humanizedData() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn set_Item(index: u32, value: bool);
        }
    }
}
