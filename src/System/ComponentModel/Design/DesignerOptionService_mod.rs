use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+DesignerOptionService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "DesignerOptionService", feature = "System+ComponentModel+Design+DesignerOptionService")]
    class DesignerOptionService: __il::Il2CppObject, contract = DesignerOptionService_Methods {
        types {
            #[cfg(feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection")]
            pub DesignerOptionCollection = crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection;
            #[cfg(feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter")]
            pub DesignerOptionConverter = crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionConverter;
        }
        methods {
            virtual(4) fn PopulateOptionCollection(options: __il::Gc<crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "DesignerOptionService/DesignerOptionCollection", feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection")]
    class DesignerOptionService_DesignerOptionCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
        }
        fields {
            pub _service: __il::Gc<crate::System::ComponentModel::Design::DesignerOptionService>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _children: __il::Gc<crate::System::Collections::ArrayList>,
            pub _properties: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection+WrappedPropertyDescriptor")]
            pub WrappedPropertyDescriptor = crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection_WrappedPropertyDescriptor;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn EnsurePopulated();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn get_Count() -> i32;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Properties() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection+WrappedPropertyDescriptor"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "DesignerOptionService/DesignerOptionCollection/WrappedPropertyDescriptor", feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionCollection+WrappedPropertyDescriptor")]
    class DesignerOptionService_DesignerOptionCollection_WrappedPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub target: __il::Gc<__il::Il2CppObject>,
            pub property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, target: __il::Gc<__il::Il2CppObject>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, target: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(6) fn get_Attributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "DesignerOptionService/DesignerOptionConverter", feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter")]
    class DesignerOptionService_DesignerOptionConverter: crate::System::ComponentModel::TypeConverter {
        types {
            #[cfg(feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter+OptionPropertyDescriptor")]
            pub OptionPropertyDescriptor = crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionConverter_OptionPropertyDescriptor;
        }
        methods {
            virtual(7) fn ConvertTo(cxt: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn GetProperties(cxt: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, value: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(11) fn GetPropertiesSupported(cxt: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter+OptionPropertyDescriptor"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "DesignerOptionService/DesignerOptionConverter/OptionPropertyDescriptor", feature = "System+ComponentModel+Design+DesignerOptionService+DesignerOptionConverter+OptionPropertyDescriptor")]
    class DesignerOptionService_DesignerOptionConverter_OptionPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub _option: __il::Gc<crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(option: __il::Gc<crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(option: __il::Gc<crate::System::ComponentModel::Design::DesignerOptionService_DesignerOptionCollection>) = ".ctor";
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
