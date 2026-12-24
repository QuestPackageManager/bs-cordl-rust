use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeListConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeListConverter", feature = "System+ComponentModel+TypeListConverter")]
    class TypeListConverter: crate::System::ComponentModel::TypeConverter, contract = TypeListConverter_Methods {
        fields {
            pub _types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _values: __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>,
        }
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn GetStandardValues(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            virtual(13) fn GetStandardValuesExclusive(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(14) fn GetStandardValuesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
