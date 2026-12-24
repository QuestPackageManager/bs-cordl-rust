use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+DataStorage")]
cordl_type! {
    #[il2cpp("System.Data.Common", "DataStorage", feature = "System+Data+Common+DataStorage")]
    class DataStorage: __il::Il2CppObject, contract = DataStorage_Methods {
        fields {
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _dataType: __il::Gc<crate::System::Type>,
            pub _storageTypeCode: crate::System::Data::Common::StorageType,
            pub _dbNullBits: __il::Gc<crate::System::Collections::BitArray>,
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
            pub _nullValue: __il::Gc<__il::Il2CppObject>,
            pub _isCloneable: bool,
            pub _isCustomDefinedType: bool,
            pub _isStringType: bool,
            pub _isValueType: bool,
        }
        methods {
            virtual(4) fn Aggregate(recordNos: __il::Gc<__il::Il2CppArray<i32>>, kind: crate::System::Data::AggregateType) -> __il::Gc<__il::Il2CppObject>;
            inst fn AggregateCount(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject>;
            abstract(5) fn Compare(recordNo1: i32, recordNo2: i32) -> i32;
            inst fn CompareBits(recordNo1: i32, recordNo2: i32) -> i32;
            abstract(6) fn CompareValueTo(recordNo1: i32, value: __il::Gc<__il::Il2CppObject>) -> i32;
            abstract(16) fn ConvertObjectToXml_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertObjectToXml";
            virtual(17) fn ConvertObjectToXml_XmlWriter_XmlRootAttribute1(value: __il::Gc<__il::Il2CppObject>, xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) = "ConvertObjectToXml";
            virtual(7) fn ConvertValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            abstract(14) fn ConvertXmlToObject_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            virtual(15) fn ConvertXmlToObject_XmlReader_XmlRootAttribute1(xmlReader: __il::Gc<crate::System::Xml::XmlReader>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            abstract(8) fn Copy(recordNo1: i32, recordNo2: i32);
            inst fn CopyBits(srcRecordNo: i32, dstRecordNo: i32);
            abstract(19) fn CopyValue(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            inst fn CopyValueInternal(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            static fn CreateStorage(column: __il::Gc<crate::System::Data::DataColumn>, dataType: __il::Gc<crate::System::Type>, typeCode: crate::System::Data::Common::StorageType) -> __il::Gc<crate::System::Data::Common::DataStorage>;
            static fn DetermineIfValueType(typeCode: crate::System::Data::Common::StorageType, dataType: __il::Gc<crate::System::Type>) -> bool;
            abstract(9) fn Get(recordNo: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetBits(recordNo: i32) -> __il::Gc<__il::Il2CppObject>;
            abstract(18) fn GetEmptyStorage(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetEmptyStorageInternal(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn GetQualifiedName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetStorageType(dataType: __il::Gc<crate::System::Type>) -> crate::System::Data::Common::StorageType;
            virtual(10) fn GetStringLength(record: i32) -> i32;
            static fn GetType(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn GetTypeStorage(storageType: crate::System::Data::Common::StorageType) -> __il::Gc<crate::System::Type>;
            inst fn HasValue(recordNo: i32) -> bool;
            static fn ImplementsINullableValue(typeCode: crate::System::Data::Common::StorageType, dataType: __il::Gc<crate::System::Type>) -> bool;
            static fn ImplementsInterfaces(typeCode: crate::System::Data::Common::StorageType, dataType: __il::Gc<crate::System::Type>, sqlType: __il::ByRefMut<bool>, nullable: __il::ByRefMut<bool>, xmlSerializable: __il::ByRefMut<bool>, changeTracking: __il::ByRefMut<bool>, revertibleChangeTracking: __il::ByRefMut<bool>);
            static fn InspectTypeForInterfaces(dataType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Tuple_4<bool, bool, bool, bool>>;
            virtual(11) fn IsNull(recordNo: i32) -> bool;
            static fn IsObjectNull(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsObjectSqlNull(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsSqlType_StorageType0(storageType: crate::System::Data::Common::StorageType) -> bool = "IsSqlType";
            static fn IsSqlType_Type1(dataType: __il::Gc<crate::System::Type>) -> bool = "IsSqlType";
            static fn IsTypeCustomType_StorageType1(typeCode: crate::System::Data::Common::StorageType) -> bool = "IsTypeCustomType";
            static fn IsTypeCustomType_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "IsTypeCustomType";
            ctor fn New_Il2CppObject_StorageType1(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, nullValue: __il::Gc<__il::Il2CppObject>, storageType: crate::System::Data::Common::StorageType);
            ctor fn New_Il2CppObject__cordl_bool_StorageType2(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, nullValue: __il::Gc<__il::Il2CppObject>, isICloneable: bool, storageType: crate::System::Data::Common::StorageType);
            ctor fn New_StorageType0(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, storageType: crate::System::Data::Common::StorageType);
            abstract(12) fn Set(recordNo: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(13) fn SetCapacity(capacity: i32);
            inst fn SetNullBit(recordNo: i32, flag: bool);
            inst fn SetNullStorage(nullbits: __il::Gc<crate::System::Collections::BitArray>);
            abstract(20) fn SetStorage(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            inst fn SetStorageInternal(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            inst fn _ctor_Il2CppObject_StorageType1(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, nullValue: __il::Gc<__il::Il2CppObject>, storageType: crate::System::Data::Common::StorageType) = ".ctor";
            inst fn _ctor_Il2CppObject__cordl_bool_StorageType2(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, nullValue: __il::Gc<__il::Il2CppObject>, isICloneable: bool, storageType: crate::System::Data::Common::StorageType) = ".ctor";
            inst fn _ctor_StorageType0(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, storageType: crate::System::Data::Common::StorageType) = ".ctor";
            inst fn get_DateTimeMode() -> crate::System::Data::DataSetDateTime;
            inst fn get_FormatProvider() -> __il::Gc<crate::System::IFormatProvider>;
        }
    }
}
