use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+TypeMember")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "TypeMember", feature = "System+Xml+Serialization+TypeMember")]
    class TypeMember: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub member: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn Equals_TypeMember_TypeMember1(tm1: __il::Gc<crate::System::Xml::Serialization::TypeMember>, tm2: __il::Gc<crate::System::Xml::Serialization::TypeMember>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
