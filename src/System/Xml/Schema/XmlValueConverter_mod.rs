use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlValueConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlValueConverter", feature = "System+Xml+Schema+XmlValueConverter")]
    class XmlValueConverter: __il::Il2CppObject, contract = XmlValueConverter_Methods {
        methods {
            abstract(58) fn ChangeType_DateTime5(value: crate::System::DateTime, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(56) fn ChangeType_Decimal3(value: crate::System::Decimal, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(60) fn ChangeType_Il2CppObject7(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver8(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver6(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(53) fn ChangeType__cordl_bool0(value: bool, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(57) fn ChangeType_f64_4(value: f64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(54) fn ChangeType_i32_1(value: i32, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            abstract(55) fn ChangeType_i64_2(value: i64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            ctor fn New();
            abstract(7) fn ToBoolean_DateTime3(value: crate::System::DateTime) -> bool = "ToBoolean";
            abstract(9) fn ToBoolean_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> bool = "ToBoolean";
            abstract(8) fn ToBoolean_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> bool = "ToBoolean";
            abstract(6) fn ToBoolean_f64_2(value: f64) -> bool = "ToBoolean";
            abstract(5) fn ToBoolean_i32_1(value: i32) -> bool = "ToBoolean";
            abstract(4) fn ToBoolean_i64_0(value: i64) -> bool = "ToBoolean";
            abstract(40) fn ToDateTimeOffset_DateTime0(value: crate::System::DateTime) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            abstract(42) fn ToDateTimeOffset_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            abstract(41) fn ToDateTimeOffset_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            abstract(37) fn ToDateTime_DateTimeOffset4(value: crate::System::DateTimeOffset) -> crate::System::DateTime = "ToDateTime";
            abstract(39) fn ToDateTime_Il2CppObject6(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime = "ToDateTime";
            abstract(38) fn ToDateTime_Il2CppString5(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "ToDateTime";
            abstract(33) fn ToDateTime__cordl_bool0(value: bool) -> crate::System::DateTime = "ToDateTime";
            abstract(36) fn ToDateTime_f64_3(value: f64) -> crate::System::DateTime = "ToDateTime";
            abstract(34) fn ToDateTime_i32_1(value: i32) -> crate::System::DateTime = "ToDateTime";
            abstract(35) fn ToDateTime_i64_2(value: i64) -> crate::System::DateTime = "ToDateTime";
            abstract(23) fn ToDecimal_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal = "ToDecimal";
            abstract(22) fn ToDecimal_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Decimal = "ToDecimal";
            abstract(27) fn ToDouble_DateTime3(value: crate::System::DateTime) -> f64 = "ToDouble";
            abstract(29) fn ToDouble_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> f64 = "ToDouble";
            abstract(28) fn ToDouble_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> f64 = "ToDouble";
            abstract(24) fn ToDouble__cordl_bool0(value: bool) -> f64 = "ToDouble";
            abstract(25) fn ToDouble_i32_1(value: i32) -> f64 = "ToDouble";
            abstract(26) fn ToDouble_i64_2(value: i64) -> f64 = "ToDouble";
            abstract(13) fn ToInt32_DateTime3(value: crate::System::DateTime) -> i32 = "ToInt32";
            abstract(15) fn ToInt32_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> i32 = "ToInt32";
            abstract(14) fn ToInt32_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> i32 = "ToInt32";
            abstract(10) fn ToInt32__cordl_bool0(value: bool) -> i32 = "ToInt32";
            abstract(12) fn ToInt32_f64_2(value: f64) -> i32 = "ToInt32";
            abstract(11) fn ToInt32_i64_1(value: i64) -> i32 = "ToInt32";
            abstract(19) fn ToInt64_DateTime3(value: crate::System::DateTime) -> i64 = "ToInt64";
            abstract(21) fn ToInt64_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> i64 = "ToInt64";
            abstract(20) fn ToInt64_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> i64 = "ToInt64";
            abstract(16) fn ToInt64__cordl_bool0(value: bool) -> i64 = "ToInt64";
            abstract(18) fn ToInt64_f64_2(value: f64) -> i64 = "ToInt64";
            abstract(17) fn ToInt64_i32_1(value: i32) -> i64 = "ToInt64";
            abstract(32) fn ToSingle_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> f32 = "ToSingle";
            abstract(31) fn ToSingle_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> f32 = "ToSingle";
            abstract(30) fn ToSingle_f64_0(value: f64) -> f32 = "ToSingle";
            abstract(49) fn ToString_DateTime6(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(50) fn ToString_DateTimeOffset7(value: crate::System::DateTimeOffset) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(46) fn ToString_Decimal3(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(51) fn ToString_Il2CppObject8(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(52) fn ToString_Il2CppObject_IXmlNamespaceResolver9(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(43) fn ToString__cordl_bool0(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(47) fn ToString_f32_4(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(48) fn ToString_f64_5(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(44) fn ToString_i32_1(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            abstract(45) fn ToString_i64_2(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor() = ".ctor";
        }
    }
}
