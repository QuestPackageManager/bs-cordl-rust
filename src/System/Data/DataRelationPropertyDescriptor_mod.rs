use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRelationPropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.Data", "DataRelationPropertyDescriptor", feature = "System+Data+DataRelationPropertyDescriptor")]
    class DataRelationPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub _Relation_k__BackingField: __il::Gc<crate::System::Data::DataRelation>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(dataRelation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(dataRelation: __il::Gc<crate::System::Data::DataRelation>) = ".ctor";
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            inst fn get_Relation() -> __il::Gc<crate::System::Data::DataRelation>;
        }
    }
}
