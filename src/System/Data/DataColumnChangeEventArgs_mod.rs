use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataColumnChangeEventArgs")]
cordl_type! {
    #[il2cpp("System.Data", "DataColumnChangeEventArgs", feature = "System+Data+DataColumnChangeEventArgs")]
    class DataColumnChangeEventArgs: crate::System::EventArgs {
        fields {
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
            pub _Row_k__BackingField: __il::Gc<crate::System::Data::DataRow>,
            pub _ProposedValue_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn InitializeColumnChangeEvent(column: __il::Gc<crate::System::Data::DataColumn>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_DataColumn_Il2CppObject1(row: __il::Gc<crate::System::Data::DataRow>, column: __il::Gc<crate::System::Data::DataColumn>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_DataRow0(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn _ctor_DataColumn_Il2CppObject1(row: __il::Gc<crate::System::Data::DataRow>, column: __il::Gc<crate::System::Data::DataColumn>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_DataRow0(row: __il::Gc<crate::System::Data::DataRow>) = ".ctor";
            inst fn get_ProposedValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_ProposedValue(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
