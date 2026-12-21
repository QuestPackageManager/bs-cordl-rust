use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Index")]
cordl_type! {
    #[il2cpp("System", "Index", feature = "System+Index")]
    struct Index {
        implements {
            crate::System::IEquatable_1<crate::System::Index>,
        }
        fields {
            pub _value: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Index1(other: crate::System::Index) -> bool = "Equals";
            static fn FromStart(value: i32) -> crate::System::Index;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetOffset(length: i32) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToStringFromEnd() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(value: i32) = ".ctor";
            inst fn get_IsFromEnd() -> bool;
            inst fn get_Value() -> i32;
            static fn op_Implicit(value: i32) -> crate::System::Index;
        }
    }
}
