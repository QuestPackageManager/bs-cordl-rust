use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CultureInfoConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CultureInfoConverter", feature = "System+ComponentModel+CultureInfoConverter")]
    class CultureInfoConverter: crate::System::ComponentModel::TypeConverter {
        fields {
            pub _values: __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>,
        }
        consts {
            DefaultInvariantCultureString: &'static str = "(Default)";
        }
        types {
            #[cfg(feature = "System+ComponentModel+CultureInfoConverter+CultureComparer")]
            pub CultureComparer = crate::System::ComponentModel::CultureInfoConverter_CultureComparer;
            #[cfg(feature = "System+ComponentModel+CultureInfoConverter+CultureInfoMapper")]
            pub CultureInfoMapper = crate::System::ComponentModel::CultureInfoConverter_CultureInfoMapper;
        }
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(16) fn GetCultureName(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn GetStandardValues(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            virtual(13) fn GetStandardValuesExclusive(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(14) fn GetStandardValuesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_DefaultCultureString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+CultureInfoConverter+CultureComparer")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CultureInfoConverter/CultureComparer", feature = "System+ComponentModel+CultureInfoConverter+CultureComparer")]
    class CultureInfoConverter_CultureComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        fields {
            pub _converter: __il::Gc<crate::System::ComponentModel::CultureInfoConverter>,
        }
        methods {
            inst fn Compare(item1: __il::Gc<__il::Il2CppObject>, item2: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(cultureConverter: __il::Gc<crate::System::ComponentModel::CultureInfoConverter>);
            inst fn _ctor(cultureConverter: __il::Gc<crate::System::ComponentModel::CultureInfoConverter>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+CultureInfoConverter+CultureInfoMapper")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CultureInfoConverter/CultureInfoMapper", feature = "System+ComponentModel+CultureInfoConverter+CultureInfoMapper")]
    class CultureInfoConverter_CultureInfoMapper: __il::Il2CppObject {
        methods {
            static fn CreateMap() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            static fn GetCultureInfoName(cultureInfoDisplayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
