use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+InclusiveRange")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "InclusiveRange", feature = "UnityEngine+Rendering+Universal+InclusiveRange")]
    struct InclusiveRange {
        fields {
            pub start: i16,
            pub end: i16,
        }
        methods {
            inst fn Clamp(min: i16, max: i16);
            inst fn Contains(index: i16) -> bool;
            inst fn Expand(index: i16);
            static fn Merge(a: crate::UnityEngine::Rendering::Universal::InclusiveRange, b: crate::UnityEngine::Rendering::Universal::InclusiveRange) -> crate::UnityEngine::Rendering::Universal::InclusiveRange;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_i16_0(startEnd: i16) = ".ctor";
            inst fn _ctor_i16_1(start: i16, end: i16) = ".ctor";
            static fn get_empty() -> crate::UnityEngine::Rendering::Universal::InclusiveRange;
            inst fn get_isEmpty() -> bool;
        }
    }
}
