use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+AABB")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "AABB", feature = "UnityEngine+Rendering+RadeonRays+AABB")]
    class AABB: __il::Il2CppObject {
        fields {
            pub Min: crate::Unity::Mathematics::float3,
            pub Max: crate::Unity::Mathematics::float3,
        }
        methods {
            inst fn Contains(rhs: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>) -> bool;
            inst fn Encapsulate_AABB0(aabb: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>) = "Encapsulate";
            inst fn Encapsulate_float3_1(point: crate::Unity::Mathematics::float3) = "Encapsulate";
            inst fn IsValid() -> bool;
            ctor fn New_0();
            ctor fn New_float3_float3_1(min: crate::Unity::Mathematics::float3, max: crate::Unity::Mathematics::float3);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_float3_float3_1(min: crate::Unity::Mathematics::float3, max: crate::Unity::Mathematics::float3) = ".ctor";
        }
    }
}
