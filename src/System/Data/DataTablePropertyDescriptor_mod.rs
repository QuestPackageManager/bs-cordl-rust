use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTablePropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.Data", "DataTablePropertyDescriptor", feature = "System+Data+DataTablePropertyDescriptor")]
    class DataTablePropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub _Table_k__BackingField: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
        }
    }
}
