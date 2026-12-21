use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+StringConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "StringConverter", feature = "System+ComponentModel+StringConverter")]
    class StringConverter: crate::System::ComponentModel::TypeConverter {
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
