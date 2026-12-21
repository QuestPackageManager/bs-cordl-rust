use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EnumConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EnumConverter", feature = "System+ComponentModel+EnumConverter")]
    class EnumConverter: crate::System::ComponentModel::TypeConverter {
        fields {
            pub values: __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn GetStandardValues(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            virtual(13) fn GetStandardValuesExclusive(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(14) fn GetStandardValuesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(15) fn IsValid(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(16) fn get_Comparer() -> __il::Gc<crate::System::Collections::IComparer>;
            inst fn get_EnumType() -> __il::Gc<crate::System::Type>;
            inst fn get_Values() -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            inst fn set_Values(value: __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>);
        }
    }
}
