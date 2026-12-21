use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentName")]
cordl_type! {
    #[il2cpp("", "EnvironmentName", feature = "EnvironmentName")]
    struct EnvironmentName {
        fields {
            pub _environmentName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Equals_EnvironmentName0(other: crate::GlobalNamespace::EnvironmentName) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(environmentName: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Equality(a: crate::GlobalNamespace::EnvironmentName, b: crate::GlobalNamespace::EnvironmentName) -> bool;
            static fn op_Implicit_EnvironmentName0(e: crate::GlobalNamespace::EnvironmentName) -> __il::Gc<__il::Il2CppString> = "op_Implicit";
            static fn op_Implicit_Il2CppString1(environmentName: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::EnvironmentName = "op_Implicit";
            static fn op_Inequality(a: crate::GlobalNamespace::EnvironmentName, b: crate::GlobalNamespace::EnvironmentName) -> bool;
        }
    }
}
