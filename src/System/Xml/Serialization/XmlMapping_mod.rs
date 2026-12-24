use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlMapping")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlMapping", feature = "System+Xml+Serialization+XmlMapping")]
    class XmlMapping: __il::Il2CppObject, contract = XmlMapping_Methods {
        fields {
            pub map: __il::Gc<crate::System::Xml::Serialization::ObjectMap>,
            pub relatedMaps: __il::Gc<crate::System::Collections::ArrayList>,
            pub format: crate::System::Xml::Serialization::SerializationFormat,
            pub source: __il::Gc<crate::System::Xml::Serialization::SerializationSource>,
            pub _elementName: __il::Gc<__il::Il2CppString>,
            pub _namespace: __il::Gc<__il::Il2CppString>,
            pub key: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn SetKey(key: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Format() -> crate::System::Xml::Serialization::SerializationFormat;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectMap() -> __il::Gc<crate::System::Xml::Serialization::ObjectMap>;
            inst fn get_RelatedMaps() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_Source() -> __il::Gc<crate::System::Xml::Serialization::SerializationSource>;
            inst fn set_Format(value: crate::System::Xml::Serialization::SerializationFormat);
            inst fn set_ObjectMap(value: __il::Gc<crate::System::Xml::Serialization::ObjectMap>);
            inst fn set_RelatedMaps(value: __il::Gc<crate::System::Collections::ArrayList>);
        }
    }
}
