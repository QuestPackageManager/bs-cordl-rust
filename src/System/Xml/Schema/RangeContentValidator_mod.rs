use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+RangeContentValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "RangeContentValidator", feature = "System+Xml+Schema+RangeContentValidator")]
    class RangeContentValidator: crate::System::Xml::Schema::ContentValidator {
        fields {
            pub firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>,
            pub positionsWithRangeTerminals: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>,
            pub positions: __il::Gc<crate::System::Xml::Schema::Positions>,
            pub minMaxNodesCount: i32,
            pub endMarkerPos: i32,
        }
        methods {
            virtual(7) fn CompleteValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>) -> bool;
            virtual(8) fn ExpectedElements(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(9) fn ExpectedParticles(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(5) fn InitValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>);
            ctor fn New(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>, endMarkerPos: i32, contentType: crate::System::Xml::Schema::XmlSchemaContentType, isEmptiable: bool, positionsWithRangeTerminals: __il::Gc<crate::System::Xml::Schema::BitSet>, minmaxNodesCount: i32);
            virtual(6) fn ValidateElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, errorCode: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>, endMarkerPos: i32, contentType: crate::System::Xml::Schema::XmlSchemaContentType, isEmptiable: bool, positionsWithRangeTerminals: __il::Gc<crate::System::Xml::Schema::BitSet>, minmaxNodesCount: i32) = ".ctor";
        }
    }
}
