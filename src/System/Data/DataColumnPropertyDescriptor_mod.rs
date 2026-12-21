use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataColumnPropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.Data", "DataColumnPropertyDescriptor", feature = "System+Data+DataColumnPropertyDescriptor")]
    class DataColumnPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub _Column_k__BackingField: __il::Gc<crate::System::Data::DataColumn>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(dataColumn: __il::Gc<crate::System::Data::DataColumn>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(dataColumn: __il::Gc<crate::System::Data::DataColumn>) = ".ctor";
            virtual(6) fn get_Attributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            inst fn get_Column() -> __il::Gc<crate::System::Data::DataColumn>;
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
