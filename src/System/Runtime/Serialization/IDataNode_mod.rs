use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDataNode")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDataNode", feature = "System+Runtime+Serialization+IDataNode")]
    interface IDataNode, contract = IDataNode_Methods {
        methods {
            virtual(17) fn Clear();
            virtual(14) fn GetData(element: __il::Gc<crate::System::Runtime::Serialization::ElementData>);
            virtual(9) fn get_ClrAssemblyName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_ClrTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_DataContractName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_DataContractNamespace() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_DataType() -> __il::Gc<crate::System::Type>;
            virtual(11) fn get_Id() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_IsFinalValue() -> bool;
            virtual(13) fn get_PreservesReferences() -> bool;
            virtual(1) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn set_ClrAssemblyName(value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn set_ClrTypeName(value: __il::Gc<__il::Il2CppString>);
            virtual(4) fn set_DataContractName(value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn set_DataContractNamespace(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_Id(value: __il::Gc<__il::Il2CppString>);
            virtual(16) fn set_IsFinalValue(value: bool);
            virtual(2) fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
