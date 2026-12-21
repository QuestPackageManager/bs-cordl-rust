use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMemberElement")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMemberElement", feature = "System+Xml+Serialization+XmlTypeMapMemberElement")]
    class XmlTypeMapMemberElement: crate::System::Xml::Serialization::XmlTypeMapMember {
        fields {
            pub _elementInfo: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>,
            pub _choiceMember: __il::Gc<__il::Il2CppString>,
            pub _isTextCollector: bool,
            pub _choiceTypeData: __il::Gc<crate::System::Xml::Serialization::TypeData>,
        }
        methods {
            inst fn FindElement(ob: __il::Gc<__il::Il2CppObject>, memberValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo>;
            ctor fn New();
            inst fn SetChoice(ob: __il::Gc<__il::Il2CppObject>, choice: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_ChoiceMember() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ChoiceTypeData() -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            inst fn get_ElementInfo() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>;
            inst fn get_IsXmlTextCollector() -> bool;
            inst fn set_ChoiceMember(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ChoiceTypeData(value: __il::Gc<crate::System::Xml::Serialization::TypeData>);
            inst fn set_ElementInfo(value: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>);
            inst fn set_IsXmlTextCollector(value: bool);
        }
    }
}
