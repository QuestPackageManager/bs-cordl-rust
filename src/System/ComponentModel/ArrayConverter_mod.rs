use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ArrayConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ArrayConverter", feature = "System+ComponentModel+ArrayConverter")]
    class ArrayConverter: crate::System::ComponentModel::CollectionConverter {
        types {
            #[cfg(feature = "System+ComponentModel+ArrayConverter+ArrayPropertyDescriptor")]
            pub ArrayPropertyDescriptor = crate::System::ComponentModel::ArrayConverter_ArrayPropertyDescriptor;
        }
        methods {
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn GetProperties(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+ArrayConverter+ArrayPropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ArrayConverter/ArrayPropertyDescriptor", feature = "System+ComponentModel+ArrayConverter+ArrayPropertyDescriptor")]
    class ArrayConverter_ArrayPropertyDescriptor: crate::System::ComponentModel::TypeConverter_SimplePropertyDescriptor {
        fields {
            pub _index: i32,
        }
        methods {
            virtual(18) fn GetValue(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(arrayType: __il::Gc<crate::System::Type>, elementType: __il::Gc<crate::System::Type>, index: i32);
            virtual(21) fn SetValue(instance: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(arrayType: __il::Gc<crate::System::Type>, elementType: __il::Gc<crate::System::Type>, index: i32) = ".ctor";
        }
    }
}
