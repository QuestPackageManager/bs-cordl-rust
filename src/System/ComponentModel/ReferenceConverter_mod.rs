use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ReferenceConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReferenceConverter", feature = "System+ComponentModel+ReferenceConverter")]
    class ReferenceConverter: crate::System::ComponentModel::TypeConverter {
        fields {
            pub _type: __il::Gc<crate::System::Type>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+ReferenceConverter+ReferenceComparer")]
            pub ReferenceComparer = crate::System::ComponentModel::ReferenceConverter_ReferenceComparer;
        }
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn GetStandardValues(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> __il::Gc<crate::System::ComponentModel::TypeConverter_StandardValuesCollection>;
            virtual(13) fn GetStandardValuesExclusive(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(14) fn GetStandardValuesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            virtual(16) fn IsValueAllowed(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+ReferenceConverter+ReferenceComparer")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReferenceConverter/ReferenceComparer", feature = "System+ComponentModel+ReferenceConverter+ReferenceComparer")]
    class ReferenceConverter_ReferenceComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        fields {
            pub _converter: __il::Gc<crate::System::ComponentModel::ReferenceConverter>,
        }
        methods {
            inst fn Compare(item1: __il::Gc<__il::Il2CppObject>, item2: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(converter: __il::Gc<crate::System::ComponentModel::ReferenceConverter>);
            inst fn _ctor(converter: __il::Gc<crate::System::ComponentModel::ReferenceConverter>) = ".ctor";
        }
    }
}
