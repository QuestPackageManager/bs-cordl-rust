use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectMap")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectMap", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectMap")]
    class ObjectMap: __il::Il2CppObject {
        fields {
            pub objectName: __il::Gc<__il::Il2CppString>,
            pub objectType: __il::Gc<crate::System::Type>,
            pub binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>,
            pub typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>,
            pub isInitObjectInfo: bool,
            pub objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>,
            pub objectId: i32,
            pub assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>,
        }
        methods {
            inst fn CreateObjectInfo(si: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::SerializationInfo>>, memberData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>;
            static fn Create_Il2CppArray_Il2CppArray_Il2CppArray_ObjectReader_i32_BinaryAssemblyInfo_SizedArray1(name: __il::Gc<__il::Il2CppString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>, typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, memberAssemIds: __il::Gc<__il::Il2CppArray<i32>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>, assemIdToAssemblyTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectMap> = "Create";
            static fn Create_Type_ObjectReader_i32_BinaryAssemblyInfo0(name: __il::Gc<__il::Il2CppString>, objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectMap> = "Create";
            ctor fn New_Il2CppArray_Il2CppArray_Il2CppArray_ObjectReader_i32_BinaryAssemblyInfo_SizedArray1(objectName: __il::Gc<__il::Il2CppString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>, typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, memberAssemIds: __il::Gc<__il::Il2CppArray<i32>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>, assemIdToAssemblyTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>);
            ctor fn New_Type_ObjectReader_i32_BinaryAssemblyInfo0(objectName: __il::Gc<__il::Il2CppString>, objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>);
            inst fn _ctor_Il2CppArray_Il2CppArray_Il2CppArray_ObjectReader_i32_BinaryAssemblyInfo_SizedArray1(objectName: __il::Gc<__il::Il2CppString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, binaryTypeEnumA: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum>>, typeInformationA: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, memberAssemIds: __il::Gc<__il::Il2CppArray<i32>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>, assemIdToAssemblyTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>) = ".ctor";
            inst fn _ctor_Type_ObjectReader_i32_BinaryAssemblyInfo0(objectName: __il::Gc<__il::Il2CppString>, objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, objectId: i32, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>) = ".ctor";
        }
    }
}
