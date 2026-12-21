use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlValueConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlValueConverter", feature = "System+Xml+Schema+XmlValueConverter")]
    class XmlValueConverter: __il::Il2CppObject {
        methods {
            virtual(58) fn ChangeType_DateTime5(value: crate::System::DateTime, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(56) fn ChangeType_Decimal3(value: crate::System::Decimal, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(60) fn ChangeType_Il2CppObject7(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver8(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver6(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(53) fn ChangeType__cordl_bool0(value: bool, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(57) fn ChangeType_f64_4(value: f64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(54) fn ChangeType_i32_1(value: i32, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(55) fn ChangeType_i64_2(value: i64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            ctor fn New();
            virtual(7) fn ToBoolean_DateTime3(value: crate::System::DateTime) -> bool = "ToBoolean";
            virtual(9) fn ToBoolean_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> bool = "ToBoolean";
            virtual(8) fn ToBoolean_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> bool = "ToBoolean";
            virtual(6) fn ToBoolean_f64_2(value: f64) -> bool = "ToBoolean";
            virtual(5) fn ToBoolean_i32_1(value: i32) -> bool = "ToBoolean";
            virtual(4) fn ToBoolean_i64_0(value: i64) -> bool = "ToBoolean";
            virtual(40) fn ToDateTimeOffset_DateTime0(value: crate::System::DateTime) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(42) fn ToDateTimeOffset_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(41) fn ToDateTimeOffset_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(37) fn ToDateTime_DateTimeOffset4(value: crate::System::DateTimeOffset) -> crate::System::DateTime = "ToDateTime";
            virtual(39) fn ToDateTime_Il2CppObject6(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime = "ToDateTime";
            virtual(38) fn ToDateTime_Il2CppString5(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "ToDateTime";
            virtual(33) fn ToDateTime__cordl_bool0(value: bool) -> crate::System::DateTime = "ToDateTime";
            virtual(36) fn ToDateTime_f64_3(value: f64) -> crate::System::DateTime = "ToDateTime";
            virtual(34) fn ToDateTime_i32_1(value: i32) -> crate::System::DateTime = "ToDateTime";
            virtual(35) fn ToDateTime_i64_2(value: i64) -> crate::System::DateTime = "ToDateTime";
            virtual(23) fn ToDecimal_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal = "ToDecimal";
            virtual(22) fn ToDecimal_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Decimal = "ToDecimal";
            virtual(27) fn ToDouble_DateTime3(value: crate::System::DateTime) -> f64 = "ToDouble";
            virtual(29) fn ToDouble_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> f64 = "ToDouble";
            virtual(28) fn ToDouble_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> f64 = "ToDouble";
            virtual(24) fn ToDouble__cordl_bool0(value: bool) -> f64 = "ToDouble";
            virtual(25) fn ToDouble_i32_1(value: i32) -> f64 = "ToDouble";
            virtual(26) fn ToDouble_i64_2(value: i64) -> f64 = "ToDouble";
            virtual(13) fn ToInt32_DateTime3(value: crate::System::DateTime) -> i32 = "ToInt32";
            virtual(15) fn ToInt32_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> i32 = "ToInt32";
            virtual(14) fn ToInt32_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> i32 = "ToInt32";
            virtual(10) fn ToInt32__cordl_bool0(value: bool) -> i32 = "ToInt32";
            virtual(12) fn ToInt32_f64_2(value: f64) -> i32 = "ToInt32";
            virtual(11) fn ToInt32_i64_1(value: i64) -> i32 = "ToInt32";
            virtual(19) fn ToInt64_DateTime3(value: crate::System::DateTime) -> i64 = "ToInt64";
            virtual(21) fn ToInt64_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) -> i64 = "ToInt64";
            virtual(20) fn ToInt64_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> i64 = "ToInt64";
            virtual(16) fn ToInt64__cordl_bool0(value: bool) -> i64 = "ToInt64";
            virtual(18) fn ToInt64_f64_2(value: f64) -> i64 = "ToInt64";
            virtual(17) fn ToInt64_i32_1(value: i32) -> i64 = "ToInt64";
            virtual(32) fn ToSingle_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> f32 = "ToSingle";
            virtual(31) fn ToSingle_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> f32 = "ToSingle";
            virtual(30) fn ToSingle_f64_0(value: f64) -> f32 = "ToSingle";
            virtual(49) fn ToString_DateTime6(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(50) fn ToString_DateTimeOffset7(value: crate::System::DateTimeOffset) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(46) fn ToString_Decimal3(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(51) fn ToString_Il2CppObject8(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver9(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(43) fn ToString__cordl_bool0(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(47) fn ToString_f32_4(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(48) fn ToString_f64_5(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(44) fn ToString_i32_1(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(45) fn ToString_i64_2(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor() = ".ctor";
        }
    }
}
