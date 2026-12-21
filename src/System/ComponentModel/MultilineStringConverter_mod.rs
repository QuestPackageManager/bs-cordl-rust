use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+MultilineStringConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "MultilineStringConverter", feature = "System+ComponentModel+MultilineStringConverter")]
    class MultilineStringConverter: crate::System::ComponentModel::TypeConverter {
        methods {
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn GetProperties(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
