use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+ListMap")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "ListMap", feature = "System+Xml+Serialization+ListMap")]
    class ListMap: crate::System::Xml::Serialization::ObjectMap {
        fields {
            pub _itemInfo: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>,
            pub _choiceMember: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FindElement_Il2CppObject_i32_Il2CppObject0(ob: __il::Gc<__il::Il2CppObject>, index: i32, memberValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo> = "FindElement";
            inst fn FindElement_Il2CppString_Il2CppString1(elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo> = "FindElement";
            inst fn FindTextElement() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo>;
            inst fn GetArrayType(itemCount: i32, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ItemInfo() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>;
            inst fn set_ChoiceMember(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ItemInfo(value: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>);
        }
    }
}
