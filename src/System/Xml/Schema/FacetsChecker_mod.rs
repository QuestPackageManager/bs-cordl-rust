use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+FacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "FacetsChecker", feature = "System+Xml+Schema+FacetsChecker")]
    class FacetsChecker: __il::Il2CppObject, contract = FacetsChecker_Methods {
        types {
            #[cfg(feature = "System+Xml+Schema+FacetsChecker+FacetsCompiler")]
            pub FacetsCompiler = crate::System::Xml::Schema::FacetsChecker_FacetsCompiler;
        }
        methods {
            virtual(4) fn CheckLexicalFacets(parseString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception>;
            inst fn CheckPatternFacets(restriction: __il::Gc<crate::System::Xml::Schema::RestrictionFacets>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            virtual(10) fn CheckValueFacets_DateTime5(value: crate::System::DateTime, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(6) fn CheckValueFacets_Decimal1(value: crate::System::Decimal, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(14) fn CheckValueFacets_Il2CppArray9(value: __il::Gc<__il::Il2CppArray<u8>>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(13) fn CheckValueFacets_Il2CppString8(value: __il::Gc<__il::Il2CppString>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(15) fn CheckValueFacets_TimeSpan10(value: crate::System::TimeSpan, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(16) fn CheckValueFacets_XmlQualifiedName11(value: __il::Gc<crate::System::Xml::XmlQualifiedName>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(12) fn CheckValueFacets_f32_7(value: f32, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(11) fn CheckValueFacets_f64_6(value: f64, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(9) fn CheckValueFacets_i16_4(value: i16, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(8) fn CheckValueFacets_i32_3(value: i32, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(7) fn CheckValueFacets_i64_2(value: i64, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            inst fn CheckWhitespaceFacets(s: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            virtual(18) fn ConstructRestriction(datatype: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, facets: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<crate::System::Xml::Schema::RestrictionFacets>;
            virtual(17) fn MatchEnumeration(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            ctor fn New();
            static fn Power(x: i32, y: i32) -> crate::System::Decimal;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+FacetsChecker+FacetsCompiler")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "FacetsChecker/FacetsCompiler", feature = "System+Xml+Schema+FacetsChecker+FacetsCompiler")]
    struct FacetsChecker_FacetsCompiler {
        fields {
            pub datatype: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>,
            pub derivedRestriction: __il::Gc<crate::System::Xml::Schema::RestrictionFacets>,
            pub baseFlags: crate::System::Xml::Schema::RestrictionFlags,
            pub baseFixedFlags: crate::System::Xml::Schema::RestrictionFlags,
            pub validRestrictionFlags: crate::System::Xml::Schema::RestrictionFlags,
            pub nonNegativeInt: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub builtInType: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub builtInEnum: crate::System::Xml::Schema::XmlTypeCode,
            pub firstPattern: bool,
            pub regStr: __il::Gc<crate::System::Text::StringBuilder>,
            pub pattern_facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaPatternFacet>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+FacetsChecker+FacetsCompiler+Map")]
            pub Map = crate::System::Xml::Schema::FacetsChecker_FacetsCompiler_Map;
        }
        methods {
            inst fn CheckDupFlag(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>, flag: crate::System::Xml::Schema::RestrictionFlags, errorCode: __il::Gc<__il::Il2CppString>);
            inst fn CheckProhibitedFlag(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>, flag: crate::System::Xml::Schema::RestrictionFlags, errorCode: __il::Gc<__il::Il2CppString>);
            inst fn CheckValue(value: __il::Gc<__il::Il2CppObject>, facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileEnumerationFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn CompileFacetCombinations();
            inst fn CompileFractionDigitsFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileLengthFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMaxExclusiveFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMaxInclusiveFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMaxLengthFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMinExclusiveFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMinInclusiveFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileMinLengthFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompilePatternFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaPatternFacet>);
            inst fn CompileTotalDigitsFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CompileWhitespaceFacet(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>);
            inst fn CopyFacetsFromBaseType();
            inst fn FinishFacetCompile();
            inst fn ParseFacetValue(datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>, facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>, code: __il::Gc<__il::Il2CppString>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppObject>;
            static fn Preprocess(pattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn SetFlag_RestrictionFlags1(flag: crate::System::Xml::Schema::RestrictionFlags) = "SetFlag";
            inst fn SetFlag_XmlSchemaFacet_RestrictionFlags0(facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>, flag: crate::System::Xml::Schema::RestrictionFlags) = "SetFlag";
            inst fn _ctor(baseDatatype: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, restriction: __il::Gc<crate::System::Xml::Schema::RestrictionFacets>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+FacetsChecker+FacetsCompiler+Map")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "FacetsChecker/FacetsCompiler/Map", feature = "System+Xml+Schema+FacetsChecker+FacetsCompiler+Map")]
    struct FacetsChecker_FacetsCompiler_Map {
        fields {
            pub _cordl_match: __il::Il2CppChar,
            pub replacement: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(m: __il::Il2CppChar, r: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
