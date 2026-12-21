use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataNode_1")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataNode`1", feature = "System+Runtime+Serialization+DataNode_1")]
    class DataNode_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IDataNode,
        }
        fields {
            pub dataType: __il::Gc<crate::System::Type>,
            pub value: T,
            pub dataContractName: __il::Gc<__il::Il2CppString>,
            pub dataContractNamespace: __il::Gc<__il::Il2CppString>,
            pub clrTypeName: __il::Gc<__il::Il2CppString>,
            pub clrAssemblyName: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub isFinalValue: bool,
        }
        methods {
            inst fn AddQualifiedNameAttribute(element: __il::Gc<crate::System::Runtime::Serialization::ElementData>, elementPrefix: __il::Gc<__il::Il2CppString>, elementName: __il::Gc<__il::Il2CppString>, elementNs: __il::Gc<__il::Il2CppString>, valueName: __il::Gc<__il::Il2CppString>, valueNs: __il::Gc<__il::Il2CppString>);
            virtual(23) fn Clear();
            virtual(22) fn GetData(element: __il::Gc<crate::System::Runtime::Serialization::ElementData>);
            inst fn GetValue() -> T;
            ctor fn New_0();
            ctor fn New_T1(value: T);
            inst fn System_Runtime_Serialization_IDataNode_get_IsFinalValue() -> bool = "System.Runtime.Serialization.IDataNode.get_IsFinalValue";
            inst fn System_Runtime_Serialization_IDataNode_set_IsFinalValue(value: bool) = "System.Runtime.Serialization.IDataNode.set_IsFinalValue";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T1(value: T) = ".ctor";
            inst fn get_ClrAssemblyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ClrTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DataContractName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DataContractNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DataType() -> __il::Gc<crate::System::Type>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PreservesReferences() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_ClrAssemblyName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ClrTypeName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DataContractName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DataContractNamespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
