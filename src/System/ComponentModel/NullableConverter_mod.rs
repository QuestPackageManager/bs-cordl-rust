use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+NullableConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "NullableConverter", feature = "System+ComponentModel+NullableConverter")]
    class NullableConverter: crate::System::ComponentModel::TypeConverter {
        fields {
            pub _NullableType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _UnderlyingType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _UnderlyingTypeConverter_k__BackingField: __il::Gc<crate::System::ComponentModel::TypeConverter>,
        }
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn CreateInstance(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, propertyValues: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn GetCreateInstanceSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(10) fn GetProperties(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(12) fn GetStandardValues(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            virtual(13) fn GetStandardValuesExclusive(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(14) fn GetStandardValuesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(15) fn IsValid(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_NullableType() -> __il::Gc<crate::System::Type>;
            inst fn get_UnderlyingType() -> __il::Gc<crate::System::Type>;
            inst fn get_UnderlyingTypeConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
        }
    }
}
