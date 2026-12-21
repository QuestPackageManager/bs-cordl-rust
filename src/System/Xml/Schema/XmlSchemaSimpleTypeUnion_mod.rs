use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleTypeUnion")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleTypeUnion", feature = "System+Xml+Schema+XmlSchemaSimpleTypeUnion")]
    class XmlSchemaSimpleTypeUnion: crate::System::Xml::Schema::XmlSchemaSimpleTypeContent {
        fields {
            pub baseTypes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlQualifiedName>>>,
            pub baseMemberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn SetBaseMemberTypes(baseMemberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_BaseMemberTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>;
            inst fn get_BaseTypes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_MemberTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlQualifiedName>>>;
            inst fn set_MemberTypes(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlQualifiedName>>>);
        }
    }
}
