use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ComponentConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ComponentConverter", feature = "System+ComponentModel+ComponentConverter")]
    class ComponentConverter: crate::System::ComponentModel::ReferenceConverter {
        methods {
            virtual(10) fn GetProperties(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
