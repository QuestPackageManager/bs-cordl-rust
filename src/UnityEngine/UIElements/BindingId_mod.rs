use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingId")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingId", feature = "UnityEngine+UIElements+BindingId")]
    struct BindingId {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::BindingId>,
        }
        fields {
            pub m_PropertyPath: crate::Unity::Properties::PropertyPath,
            pub m_Path: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Equals_BindingId0(other: crate::UnityEngine::UIElements::BindingId) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_ByRef1(path: __il::ByRef<crate::Unity::Properties::PropertyPath>) = ".ctor";
            inst fn _ctor_Il2CppString0(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Equality(lhs: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, rhs: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) -> bool;
            static fn op_Implicit_ByRef0(vep: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) -> crate::Unity::Properties::PropertyPath = "op_Implicit";
            static fn op_Implicit_ByRef1(vep: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) -> __il::Gc<__il::Il2CppString> = "op_Implicit";
            static fn op_Implicit_ByRef3(path: __il::ByRef<crate::Unity::Properties::PropertyPath>) -> crate::UnityEngine::UIElements::BindingId = "op_Implicit";
            static fn op_Implicit_Il2CppString2(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::BindingId = "op_Implicit";
            static fn op_Inequality(lhs: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, rhs: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) -> bool;
        }
    }
}
