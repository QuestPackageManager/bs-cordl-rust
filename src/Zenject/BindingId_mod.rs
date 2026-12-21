use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindingId")]
cordl_type! {
    #[il2cpp("Zenject", "BindingId", feature = "Zenject+BindingId")]
    struct BindingId {
        implements {
            crate::System::IEquatable_1<crate::Zenject::BindingId>,
        }
        fields {
            pub _type: __il::Gc<crate::System::Type>,
            pub _identifier: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Equals_BindingId1(that: crate::Zenject::BindingId) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Identifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            static fn op_Equality(left: crate::Zenject::BindingId, right: crate::Zenject::BindingId) -> bool;
            static fn op_Inequality(left: crate::Zenject::BindingId, right: crate::Zenject::BindingId) -> bool;
            inst fn set_Identifier(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Type(value: __il::Gc<crate::System::Type>);
        }
    }
}
