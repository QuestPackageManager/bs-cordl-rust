use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+StringStorage")]
cordl_type! {
    #[il2cpp("System.Data.Common", "StringStorage", feature = "System+Data+Common+StringStorage")]
    class StringStorage: crate::System::Data::Common::DataStorage {
        fields {
            pub _values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(4) fn Aggregate(recordNos: __il::Gc<__il::Il2CppArray<i32>>, kind: crate::System::Data::AggregateType) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn Compare(recordNo1: i32, recordNo2: i32) -> i32;
            virtual(6) fn CompareValueTo(recordNo: i32, value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(16) fn ConvertObjectToXml(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn ConvertValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn ConvertXmlToObject(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn Copy(recordNo1: i32, recordNo2: i32);
            virtual(19) fn CopyValue(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            virtual(9) fn Get(recordNo: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn GetEmptyStorage(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn GetStringLength(record: i32) -> i32;
            virtual(11) fn IsNull(record: i32) -> bool;
            ctor fn New(column: __il::Gc<crate::System::Data::DataColumn>);
            virtual(12) fn Set(record: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(13) fn SetCapacity(capacity: i32);
            virtual(20) fn SetStorage(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            inst fn _ctor(column: __il::Gc<crate::System::Data::DataColumn>) = ".ctor";
        }
    }
}
