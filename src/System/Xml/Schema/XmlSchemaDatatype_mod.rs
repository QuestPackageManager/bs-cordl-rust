use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaDatatype")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaDatatype", feature = "System+Xml+Schema+XmlSchemaDatatype")]
    class XmlSchemaDatatype: __il::Il2CppObject, contract = XmlSchemaDatatype_Methods {
        methods {
            abstract(14) fn Compare(value1: __il::Gc<__il::Il2CppObject>, value2: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn ConcatenatedToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            abstract(21) fn DeriveByList(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            abstract(20) fn DeriveByRestriction(facets: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            static fn DeriveByUnion(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>, schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            static fn FromXdrName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            static fn FromXmlTokenizedType(token: crate::System::Xml::XmlTokenizedType) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            static fn FromXmlTokenizedTypeXsd(token: crate::System::Xml::XmlTokenizedType) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            abstract(24) fn IsComparable(dtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            virtual(9) fn IsDerivedFrom(datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            abstract(23) fn IsEqual(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            abstract(6) fn ParseValue_Il2CppString_XmlNameTable_IXmlNamespaceResolver0(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ParseValue";
            abstract(15) fn ParseValue__cordl_bool1(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, createAtomicValue: bool) -> __il::Gc<__il::Il2CppObject> = "ParseValue";
            abstract(17) fn TryParseValue_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception> = "TryParseValue";
            abstract(16) fn TryParseValue_Il2CppString0(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception> = "TryParseValue";
            inst fn TypeCodeToString(typeCode: crate::System::Xml::Schema::XmlTypeCode) -> __il::Gc<__il::Il2CppString>;
            abstract(22) fn VerifySchemaValid(notations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, caller: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            static fn XdrCanonizeUri(uri: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            abstract(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            abstract(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            abstract(10) fn get_HasLexicalFacets() -> bool;
            abstract(11) fn get_HasValueFacets() -> bool;
            abstract(13) fn get_Restriction() -> __il::Gc<crate::System::Xml::Schema::RestrictionFacets>;
            abstract(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            inst fn get_TypeCodeString() -> __il::Gc<__il::Il2CppString>;
            abstract(12) fn get_ValueConverter() -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            abstract(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(7) fn get_Variety() -> crate::System::Xml::Schema::XmlSchemaDatatypeVariety;
        }
    }
}
