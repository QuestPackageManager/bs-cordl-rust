use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+DatatypeImplementation")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DatatypeImplementation", feature = "System+Xml+Schema+DatatypeImplementation")]
    class DatatypeImplementation: crate::System::Xml::Schema::XmlSchemaDatatype, contract = DatatypeImplementation_Methods {
        fields {
            pub variety: crate::System::Xml::Schema::XmlSchemaDatatypeVariety,
            pub restriction: __il::Gc<crate::System::Xml::Schema::RestrictionFacets>,
            pub baseType: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>,
            pub valueConverter: __il::Gc<crate::System::Xml::Schema::XmlValueConverter>,
            pub parentSchemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+DatatypeImplementation+SchemaDatatypeMap")]
            pub SchemaDatatypeMap = crate::System::Xml::Schema::DatatypeImplementation_SchemaDatatypeMap;
        }
        methods {
            inst fn Compare(value1: __il::Gc<__il::Il2CppArray<u8>>, value2: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            static fn CreateBuiltinTypes();
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            virtual(21) fn DeriveByList_XmlSchemaType0(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype> = "DeriveByList";
            inst fn DeriveByList_i32_XmlSchemaType1(minSize: i32, schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype> = "DeriveByList";
            virtual(20) fn DeriveByRestriction(facets: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            static fn DeriveByUnion(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>, schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            static fn FinishBuiltinType(derivedType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            static fn FromTypeName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            static fn FromXdrName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            static fn FromXmlTokenizedType(token: crate::System::Xml::XmlTokenizedType) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            static fn FromXmlTokenizedTypeXsd(token: crate::System::Xml::XmlTokenizedType) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            static fn GetBuiltInTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>;
            static fn GetNormalizedStringTypeV1Compat() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            static fn GetPrimitiveTypeCode(typeCode: crate::System::Xml::Schema::XmlTypeCode) -> crate::System::Xml::Schema::XmlTypeCode;
            static fn GetSimpleTypeFromTypeCode(typeCode: crate::System::Xml::Schema::XmlTypeCode) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            static fn GetSimpleTypeFromXsdType(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            static fn GetTokenTypeV1Compat() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn GetTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn IsComparable(dtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            virtual(9) fn IsDerivedFrom(datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            virtual(23) fn IsEqual(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            virtual(6) fn ParseValue_Il2CppString_XmlNameTable_IXmlNamespaceResolver0(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ParseValue";
            virtual(15) fn ParseValue__cordl_bool1(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, createAtomicValue: bool) -> __il::Gc<__il::Il2CppObject> = "ParseValue";
            static fn StartBuiltinType(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, dataType: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            virtual(17) fn TryParseValue(value: __il::Gc<__il::Il2CppObject>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            virtual(22) fn VerifySchemaValid(notations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, caller: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn _ctor() = ".ctor";
            static fn get_AnySimpleType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_Base() -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(10) fn get_HasLexicalFacets() -> bool;
            virtual(11) fn get_HasValueFacets() -> bool;
            abstract(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(13) fn get_Restriction() -> __il::Gc<crate::System::Xml::Schema::RestrictionFacets>;
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            static fn get_UntypedAtomicType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            abstract(27) fn get_ValidRestrictionFlags() -> crate::System::Xml::Schema::RestrictionFlags;
            virtual(12) fn get_ValueConverter() -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(7) fn get_Variety() -> crate::System::Xml::Schema::XmlSchemaDatatypeVariety;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+DatatypeImplementation+SchemaDatatypeMap")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DatatypeImplementation/SchemaDatatypeMap", feature = "System+Xml+Schema+DatatypeImplementation+SchemaDatatypeMap")]
    class DatatypeImplementation_SchemaDatatypeMap: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>,
            pub parentIndex: i32,
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New_Il2CppString_DatatypeImplementation0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>);
            ctor fn New_i32_1(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, parentIndex: i32);
            inst fn _ctor_Il2CppString_DatatypeImplementation0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>) = ".ctor";
            inst fn _ctor_i32_1(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, parentIndex: i32) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ParentIndex() -> i32;
            static fn op_Explicit(sdm: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation_SchemaDatatypeMap>) -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
        }
    }
}
