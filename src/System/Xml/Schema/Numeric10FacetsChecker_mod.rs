use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Numeric10FacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Numeric10FacetsChecker", feature = "System+Xml+Schema+Numeric10FacetsChecker")]
    class Numeric10FacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        fields {
            pub maxValue: crate::System::Decimal,
            pub minValue: crate::System::Decimal,
        }
        methods {
            inst fn CheckTotalAndFractionDigits(value: crate::System::Decimal, totalDigits: i32, fractionDigits: i32, checkTotal: bool, checkFraction: bool) -> __il::Gc<crate::System::Exception>;
            virtual(6) fn CheckValueFacets_Decimal1(value: crate::System::Decimal, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(9) fn CheckValueFacets_i16_4(value: i16, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(8) fn CheckValueFacets_i32_3(value: i32, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(7) fn CheckValueFacets_i64_2(value: i64, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            inst fn MatchEnumeration_Decimal_XmlValueConverter1(value: crate::System::Decimal, enumeration: __il::Gc<crate::System::Collections::ArrayList>, valueConverter: __il::Gc<crate::System::Xml::Schema::XmlValueConverter>) -> bool = "MatchEnumeration";
            virtual(17) fn MatchEnumeration_Il2CppObject_XmlSchemaDatatype0(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            ctor fn New(minVal: crate::System::Decimal, maxVal: crate::System::Decimal);
            inst fn _ctor(minVal: crate::System::Decimal, maxVal: crate::System::Decimal) = ".ctor";
        }
    }
}
