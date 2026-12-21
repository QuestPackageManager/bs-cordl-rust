use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+PrimaryKeyTypeConverter")]
cordl_type! {
    #[il2cpp("System.Data", "PrimaryKeyTypeConverter", feature = "System+Data+PrimaryKeyTypeConverter")]
    class PrimaryKeyTypeConverter: crate::System::ComponentModel::ReferenceConverter {
        methods {
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
