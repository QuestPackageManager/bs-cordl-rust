use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+EnumMap")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "EnumMap", feature = "System+Xml+Serialization+EnumMap")]
    class EnumMap: crate::System::Xml::Serialization::ObjectMap {
        fields {
            pub _members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Serialization::EnumMap_EnumMapMember>>>,
            pub _isFlags: bool,
            pub _enumNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _xmlNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _values: __il::Gc<__il::Il2CppArray<i64>>,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+EnumMap+EnumMapMember")]
            pub EnumMapMember = crate::System::Xml::Serialization::EnumMap_EnumMapMember;
        }
        methods {
            inst fn GetEnumName(typeName: __il::Gc<__il::Il2CppString>, xmlName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetXmlName(typeName: __il::Gc<__il::Il2CppString>, enumValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Serialization::EnumMap_EnumMapMember>>>, isFlags: bool);
            inst fn _ctor(members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Serialization::EnumMap_EnumMapMember>>>, isFlags: bool) = ".ctor";
            inst fn get_EnumNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_IsFlags() -> bool;
            inst fn get_Values() -> __il::Gc<__il::Il2CppArray<i64>>;
            inst fn get_XmlNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+EnumMap+EnumMapMember")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "EnumMap/EnumMapMember", feature = "System+Xml+Serialization+EnumMap+EnumMapMember")]
    class EnumMap_EnumMapMember: __il::Il2CppObject {
        fields {
            pub _xmlName: __il::Gc<__il::Il2CppString>,
            pub _enumName: __il::Gc<__il::Il2CppString>,
            pub _value: i64,
        }
        methods {
            ctor fn New(xmlName: __il::Gc<__il::Il2CppString>, enumName: __il::Gc<__il::Il2CppString>, value: i64);
            inst fn _ctor(xmlName: __il::Gc<__il::Il2CppString>, enumName: __il::Gc<__il::Il2CppString>, value: i64) = ".ctor";
            inst fn get_EnumName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> i64;
            inst fn get_XmlName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
