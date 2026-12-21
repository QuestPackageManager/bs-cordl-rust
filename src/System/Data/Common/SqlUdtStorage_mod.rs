use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+SqlUdtStorage")]
cordl_type! {
    #[il2cpp("System.Data.Common", "SqlUdtStorage", feature = "System+Data+Common+SqlUdtStorage")]
    class SqlUdtStorage: crate::System::Data::Common::DataStorage {
        fields {
            pub _values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _implementsIXmlSerializable: bool,
            pub _implementsIComparable: bool,
        }
        methods {
            virtual(4) fn Aggregate(records: __il::Gc<__il::Il2CppArray<i32>>, kind: crate::System::Data::AggregateType) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn Compare(recordNo1: i32, recordNo2: i32) -> i32;
            virtual(6) fn CompareValueTo(recordNo1: i32, value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(16) fn ConvertObjectToXml_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertObjectToXml";
            virtual(17) fn ConvertObjectToXml_XmlWriter_XmlRootAttribute1(value: __il::Gc<__il::Il2CppObject>, xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) = "ConvertObjectToXml";
            virtual(14) fn ConvertXmlToObject_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            virtual(15) fn ConvertXmlToObject_XmlReader_XmlRootAttribute1(xmlReader: __il::Gc<crate::System::Xml::XmlReader>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            virtual(8) fn Copy(recordNo1: i32, recordNo2: i32);
            virtual(19) fn CopyValue(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            virtual(9) fn Get(recordNo: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn GetEmptyStorage(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn GetStaticNullForUdtType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(11) fn IsNull(record: i32) -> bool;
            ctor fn New_DataColumn_Type0(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New_Il2CppObject1(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, nullValue: __il::Gc<__il::Il2CppObject>);
            virtual(12) fn Set(recordNo: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(13) fn SetCapacity(capacity: i32);
            virtual(20) fn SetStorage(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            inst fn _ctor_DataColumn_Type0(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Il2CppObject1(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, nullValue: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
