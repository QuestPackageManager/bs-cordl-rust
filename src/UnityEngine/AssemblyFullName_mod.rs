use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssemblyFullName")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssemblyFullName", feature = "UnityEngine+AssemblyFullName")]
    struct AssemblyFullName {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Version: crate::UnityEngine::AssemblyVersion,
            pub PublicKeyToken: __il::Gc<__il::Il2CppString>,
            pub Culture: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
