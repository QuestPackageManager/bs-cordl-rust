use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlDecimal")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlDecimal", feature = "System+Data+SqlTypes+SqlDecimal")]
    struct SqlDecimal {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _bStatus: u8,
            pub _bLen: u8,
            pub _bPrec: u8,
            pub _bScale: u8,
            pub _data1: u32,
            pub _data2: u32,
            pub _data3: u32,
            pub _data4: u32,
        }
        methods {
            inst fn AddULong(ulAdd: u32);
            inst fn AdjustScale(digits: i32, fRound: bool);
            static fn BGetPrecUI4(value: u32) -> u8;
            static fn BGetPrecUI8(dwlVal: u64) -> u8;
            inst fn CalculatePrecision() -> u8;
            static fn ChFromDigit(uiDigit: u32) -> __il::Il2CppChar;
            static fn CheckValidPrecScale(bPrec: u8, bScale: u8);
            inst fn CompareNm(snumOp: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::EComparison;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlDecimal1(value: crate::System::Data::SqlTypes::SqlDecimal) -> i32 = "CompareTo";
            static fn DWL(lo: u32, hi: u32) -> u64;
            inst fn DivByULong(iDivisor: u32) -> u32;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FGt10_38_0() -> bool = "FGt10_38";
            inst fn FGt10_38_Il2CppArray1(rglData: __il::Gc<__il::Il2CppArray<u32>>) -> bool = "FGt10_38";
            inst fn FZero() -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GreaterThan(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn HI(x: u64) -> u32;
            inst fn LAbsCmp(snumOp: crate::System::Data::SqlTypes::SqlDecimal) -> i32;
            static fn LO(x: u64) -> u32;
            static fn LessThan(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn MpDiv(rgulU: __il::Gc<__il::Il2CppArray<u32>>, ciulU: i32, rgulD: __il::Gc<__il::Il2CppArray<u32>>, ciulD: i32, rgulQ: __il::Gc<__il::Il2CppArray<u32>>, ciulQ: __il::ByRefMut<i32>, rgulR: __il::Gc<__il::Il2CppArray<u32>>, ciulR: __il::ByRefMut<i32>);
            static fn MpDiv1(rgulU: __il::Gc<__il::Il2CppArray<u32>>, ciulU: __il::ByRefMut<i32>, iulD: u32, iulR: __il::ByRefMut<u32>);
            static fn MpMove(rgulS: __il::Gc<__il::Il2CppArray<u32>>, ciulS: i32, rgulD: __il::Gc<__il::Il2CppArray<u32>>, ciulD: __il::ByRefMut<i32>);
            static fn MpMul1(piulD: __il::Gc<__il::Il2CppArray<u32>>, ciulD: __il::ByRefMut<i32>, iulX: u32);
            static fn MpNormalize(rgulU: __il::Gc<__il::Il2CppArray<u32>>, ciulU: __il::ByRefMut<i32>);
            static fn MpSet(rgulD: __il::Gc<__il::Il2CppArray<u32>>, ciulD: __il::ByRefMut<i32>, iulN: u32);
            inst fn MultByULong(uiMultiplier: u32);
            static fn Parse(s: __il::Gc<__il::Il2CppString>) -> crate::System::Data::SqlTypes::SqlDecimal;
            inst fn SetPositive();
            inst fn SetSignBit(fPositive: bool);
            inst fn SetToZero();
            inst fn StoreFromWorkingArray(rguiData: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn ToDecimal() -> crate::System::Decimal;
            inst fn ToDouble() -> f64;
            inst fn ToSqlDouble() -> crate::System::Data::SqlTypes::SqlDouble;
            inst fn ToSqlInt64() -> crate::System::Data::SqlTypes::SqlInt64;
            inst fn ToSqlMoney() -> crate::System::Data::SqlTypes::SqlMoney;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn VerifyPrecision(precision: u8) -> bool;
            static fn ZeroToMaxLen(rgulData: __il::Gc<__il::Il2CppArray<u32>>, cUI4sCur: i32);
            inst fn _ctor_Decimal1(value: crate::System::Decimal) = ".ctor";
            inst fn _ctor_Il2CppArray_u8_u8_u8__cordl_bool4(rglData: __il::Gc<__il::Il2CppArray<u32>>, bLen: u8, bPrec: u8, bScale: u8, fPositive: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_i32_2(value: i32) = ".ctor";
            inst fn _ctor_i64_3(value: i64) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_IsNull() -> bool;
            inst fn get_IsPositive() -> bool;
            inst fn get_Scale() -> u8;
            inst fn get_Value() -> crate::System::Decimal;
            static fn op_Addition(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDecimal;
            static fn op_Division(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDecimal;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit_Decimal0(x: crate::System::Decimal) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_SqlByte2(x: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_SqlInt16_3(x: crate::System::Data::SqlTypes::SqlInt16) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_SqlInt32_4(x: crate::System::Data::SqlTypes::SqlInt32) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_SqlInt64_5(x: crate::System::Data::SqlTypes::SqlInt64) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_SqlMoney6(x: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_Implicit_i64_1(x: i64) -> crate::System::Data::SqlTypes::SqlDecimal = "op_Implicit";
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Multiply(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDecimal;
            static fn op_Subtraction(x: crate::System::Data::SqlTypes::SqlDecimal, y: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDecimal;
            static fn op_UnaryNegation(x: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDecimal;
        }
    }
}
