use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObject")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObject", feature = "System+Xml+Schema+XmlSchemaObject")]
    class XmlSchemaObject: __il::Il2CppObject, contract = XmlSchemaObject_Methods {
        fields {
            pub lineNum: i32,
            pub linePos: i32,
            pub sourceUri: __il::Gc<__il::Il2CppString>,
            pub namespaces: __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>,
            pub parent: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
            pub isProcessing: bool,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            virtual(4) fn OnAdd(container: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, item: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn OnClear(container: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            virtual(5) fn OnRemove(container: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, item: __il::Gc<__il::Il2CppObject>);
            virtual(9) fn SetUnhandledAttributes(moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_IdAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsProcessing() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespaces() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>;
            inst fn get_Parent() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            inst fn get_SourceUri() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn set_IdAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsProcessing(value: bool);
            inst fn set_LineNumber(value: i32);
            inst fn set_LinePosition(value: i32);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Namespaces(value: __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>);
            inst fn set_Parent(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn set_SourceUri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
