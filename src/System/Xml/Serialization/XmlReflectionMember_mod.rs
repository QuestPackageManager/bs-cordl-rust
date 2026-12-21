use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlReflectionMember")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlReflectionMember", feature = "System+Xml+Serialization+XmlReflectionMember")]
    class XmlReflectionMember: __il::Il2CppObject {
        fields {
            pub isReturnValue: bool,
            pub memberName: __il::Gc<__il::Il2CppString>,
            pub memberType: __il::Gc<crate::System::Type>,
            pub xmlAttributes: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>,
            pub declaringType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, attributes: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, attributes: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>) = ".ctor";
            inst fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            inst fn get_IsReturnValue() -> bool;
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MemberType() -> __il::Gc<crate::System::Type>;
            inst fn get_XmlAttributes() -> __il::Gc<crate::System::Xml::Serialization::XmlAttributes>;
            inst fn set_DeclaringType(value: __il::Gc<crate::System::Type>);
        }
    }
}
