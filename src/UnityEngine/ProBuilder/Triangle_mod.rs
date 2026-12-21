use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Triangle")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Triangle", feature = "UnityEngine+ProBuilder+Triangle")]
    struct Triangle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::Triangle>,
        }
        fields {
            pub m_A: i32,
            pub m_B: i32,
            pub m_C: i32,
        }
        methods {
            inst fn ContainsEdge(edge: crate::UnityEngine::ProBuilder::Edge) -> bool;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Triangle0(other: crate::UnityEngine::ProBuilder::Triangle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAdjacent(other: crate::UnityEngine::ProBuilder::Triangle) -> bool;
            inst fn _ctor(a: i32, b: i32, c: i32) = ".ctor";
            inst fn get_a() -> i32;
            inst fn get_b() -> i32;
            inst fn get_c() -> i32;
            inst fn get_indices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
        }
    }
}
