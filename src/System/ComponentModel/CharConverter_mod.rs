use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CharConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CharConverter", feature = "System+ComponentModel+CharConverter")]
    class CharConverter: crate::System::ComponentModel::TypeConverter {
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
