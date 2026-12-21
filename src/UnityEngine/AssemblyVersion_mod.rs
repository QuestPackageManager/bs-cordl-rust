use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssemblyVersion")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssemblyVersion", feature = "UnityEngine+AssemblyVersion")]
    struct AssemblyVersion {
        fields {
            pub major: u16,
            pub minor: u16,
            pub build: u16,
            pub revision: u16,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(lhs: crate::UnityEngine::AssemblyVersion, rhs: crate::UnityEngine::AssemblyVersion) -> bool;
        }
    }
}
