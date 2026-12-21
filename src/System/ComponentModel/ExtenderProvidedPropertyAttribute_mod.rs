use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ExtenderProvidedPropertyAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ExtenderProvidedPropertyAttribute", feature = "System+ComponentModel+ExtenderProvidedPropertyAttribute")]
    class ExtenderProvidedPropertyAttribute: crate::System::Attribute {
        fields {
            pub _ExtenderProperty_k__BackingField: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>,
            pub _Provider_k__BackingField: __il::Gc<crate::System::ComponentModel::IExtenderProvider>,
            pub _ReceiverType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn Create(extenderProperty: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, receiverType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>) -> __il::Gc<crate::System::ComponentModel::ExtenderProvidedPropertyAttribute>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(6) fn IsDefaultAttribute() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ExtenderProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            inst fn get_Provider() -> __il::Gc<crate::System::ComponentModel::IExtenderProvider>;
            inst fn get_ReceiverType() -> __il::Gc<crate::System::Type>;
            inst fn set_ExtenderProperty(value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            inst fn set_Provider(value: __il::Gc<crate::System::ComponentModel::IExtenderProvider>);
            inst fn set_ReceiverType(value: __il::Gc<crate::System::Type>);
        }
    }
}
