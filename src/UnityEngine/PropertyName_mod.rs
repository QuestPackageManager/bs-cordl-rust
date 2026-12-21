use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PropertyName")]
cordl_type! {
    #[il2cpp("UnityEngine", "PropertyName", feature = "UnityEngine+PropertyName")]
    struct PropertyName {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::PropertyName>,
        }
        fields {
            pub id: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PropertyName1(other: crate::UnityEngine::PropertyName) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn IsNullOrEmpty(prop: crate::UnityEngine::PropertyName) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_PropertyName1(other: crate::UnityEngine::PropertyName) = ".ctor";
            static fn op_Equality(lhs: crate::UnityEngine::PropertyName, rhs: crate::UnityEngine::PropertyName) -> bool;
            static fn op_Implicit(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::PropertyName;
        }
    }
}
