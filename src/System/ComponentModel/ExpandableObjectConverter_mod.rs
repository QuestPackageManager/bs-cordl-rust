use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ExpandableObjectConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ExpandableObjectConverter", feature = "System+ComponentModel+ExpandableObjectConverter")]
    class ExpandableObjectConverter: crate::System::ComponentModel::TypeConverter {
        methods {
            virtual(10) fn GetProperties(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
