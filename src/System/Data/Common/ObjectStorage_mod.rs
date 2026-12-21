use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+ObjectStorage")]
cordl_type! {
    #[il2cpp("System.Data.Common", "ObjectStorage", feature = "System+Data+Common+ObjectStorage")]
    class ObjectStorage: crate::System::Data::Common::DataStorage {
        fields {
            pub _values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _implementsIXmlSerializable: bool,
        }
        types {
            #[cfg(feature = "System+Data+Common+ObjectStorage+Families")]
            pub Families = crate::System::Data::Common::ObjectStorage_Families;
            #[cfg(feature = "System+Data+Common+ObjectStorage+TempAssemblyComparer")]
            pub TempAssemblyComparer = crate::System::Data::Common::ObjectStorage_TempAssemblyComparer;
        }
        methods {
            virtual(4) fn Aggregate(records: __il::Gc<__il::Il2CppArray<i32>>, kind: crate::System::Data::AggregateType) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn Compare(recordNo1: i32, recordNo2: i32) -> i32;
            inst fn CompareTo(valueNo1: __il::Gc<__il::Il2CppObject>, valueNo2: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(6) fn CompareValueTo(recordNo1: i32, value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn CompareWithFamilies(valueNo1: __il::Gc<__il::Il2CppObject>, valueNo2: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(16) fn ConvertObjectToXml_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertObjectToXml";
            virtual(17) fn ConvertObjectToXml_XmlWriter_XmlRootAttribute1(value: __il::Gc<__il::Il2CppObject>, xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) = "ConvertObjectToXml";
            virtual(14) fn ConvertXmlToObject_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            virtual(15) fn ConvertXmlToObject_XmlReader_XmlRootAttribute1(xmlReader: __il::Gc<crate::System::Xml::XmlReader>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            virtual(8) fn Copy(recordNo1: i32, recordNo2: i32);
            virtual(19) fn CopyValue(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            virtual(9) fn Get(recordNo: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn GetEmptyStorage(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetFamily(dataType: __il::Gc<crate::System::Type>) -> crate::System::Data::Common::ObjectStorage_Families;
            static fn GetXmlSerializer_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializer> = "GetXmlSerializer";
            static fn GetXmlSerializer_XmlRootAttribute1(_cordl_type: __il::Gc<crate::System::Type>, attribute: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializer> = "GetXmlSerializer";
            virtual(11) fn IsNull(record: i32) -> bool;
            ctor fn New(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>);
            virtual(12) fn Set(recordNo: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(13) fn SetCapacity(capacity: i32);
            virtual(20) fn SetStorage(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            static fn VerifyIDynamicMetaObjectProvider(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(column: __il::Gc<crate::System::Data::DataColumn>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+Common+ObjectStorage+Families")]
cordl_type! {
    #[il2cpp("System.Data.Common", "ObjectStorage/Families")]
    enum ObjectStorage_Families: i32 {
        ARRAY = 4i32,
        BOOLEAN = 3i32,
        DATETIME = 0i32,
        NUMBER = 1i32,
        STRING = 2i32,
    }
}
#[cfg(feature = "cordl_class_System+Data+Common+ObjectStorage+TempAssemblyComparer")]
cordl_type! {
    #[il2cpp("System.Data.Common", "ObjectStorage/TempAssemblyComparer", feature = "System+Data+Common+ObjectStorage+TempAssemblyComparer")]
    class ObjectStorage_TempAssemblyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>>>,
        }
        methods {
            inst fn Equals(x: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>>, y: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>>) -> bool;
            inst fn GetHashCode(obj: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
