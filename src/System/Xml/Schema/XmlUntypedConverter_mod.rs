use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlUntypedConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlUntypedConverter", feature = "System+Xml+Schema+XmlUntypedConverter")]
    class XmlUntypedConverter: crate::System::Xml::Schema::XmlListConverter {
        fields {
            pub allowListToList: bool,
        }
        methods {
            virtual(62) fn ChangeListType(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTypeWildcardDestination(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTypeWildcardSource(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(58) fn ChangeType_DateTime1(value: crate::System::DateTime, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(56) fn ChangeType_Decimal2(value: crate::System::Decimal, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver7(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver6(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(53) fn ChangeType__cordl_bool0(value: bool, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(57) fn ChangeType_f64_3(value: f64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(54) fn ChangeType_i32_4(value: i32, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(55) fn ChangeType_i64_5(value: i64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            ctor fn New_0();
            ctor fn New_XmlUntypedConverter__cordl_bool1(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlUntypedConverter>, allowListToList: bool);
            inst fn SupportsType(clrType: __il::Gc<crate::System::Type>) -> bool;
            virtual(9) fn ToBoolean_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> bool = "ToBoolean";
            virtual(8) fn ToBoolean_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "ToBoolean";
            virtual(42) fn ToDateTimeOffset_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(41) fn ToDateTimeOffset_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(39) fn ToDateTime_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime = "ToDateTime";
            virtual(38) fn ToDateTime_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "ToDateTime";
            virtual(23) fn ToDecimal_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal = "ToDecimal";
            virtual(22) fn ToDecimal_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Decimal = "ToDecimal";
            virtual(29) fn ToDouble_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> f64 = "ToDouble";
            virtual(28) fn ToDouble_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> f64 = "ToDouble";
            virtual(15) fn ToInt32_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> i32 = "ToInt32";
            virtual(14) fn ToInt32_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> i32 = "ToInt32";
            virtual(21) fn ToInt64_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> i64 = "ToInt64";
            virtual(20) fn ToInt64_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> i64 = "ToInt64";
            virtual(32) fn ToSingle_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> f32 = "ToSingle";
            virtual(31) fn ToSingle_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> f32 = "ToSingle";
            virtual(49) fn ToString_DateTime1(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(50) fn ToString_DateTimeOffset2(value: crate::System::DateTimeOffset) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(46) fn ToString_Decimal3(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver8(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(43) fn ToString__cordl_bool0(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(47) fn ToString_f32_7(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(48) fn ToString_f64_4(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(44) fn ToString_i32_5(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(45) fn ToString_i64_6(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlUntypedConverter__cordl_bool1(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlUntypedConverter>, allowListToList: bool) = ".ctor";
        }
    }
}
