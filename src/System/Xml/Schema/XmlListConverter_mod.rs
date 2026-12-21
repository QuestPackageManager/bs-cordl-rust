use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlListConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlListConverter", feature = "System+Xml+Schema+XmlListConverter")]
    class XmlListConverter: crate::System::Xml::Schema::XmlBaseConverter {
        fields {
            pub atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlValueConverter>,
        }
        methods {
            virtual(62) fn ChangeListType(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(61) fn ChangeType(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            static fn Create(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlValueConverter>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            inst fn CreateInvalidClrMappingException(sourceType: __il::Gc<crate::System::Type>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            inst fn IsListType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn ListAsString(list: __il::Gc<crate::System::Collections::IEnumerable>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_XmlBaseConverter0(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>);
            ctor fn New_XmlBaseConverter_Type1(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>, clrTypeDefault: __il::Gc<crate::System::Type>);
            ctor fn New_XmlSchemaType2(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn StringAsList(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn ToArray<T>(list: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ToList(list: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<crate::System::Collections::IList>;
            inst fn _ctor_XmlBaseConverter0(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>) = ".ctor";
            inst fn _ctor_XmlBaseConverter_Type1(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>, clrTypeDefault: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_XmlSchemaType2(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
