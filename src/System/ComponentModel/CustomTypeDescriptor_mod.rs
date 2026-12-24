use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CustomTypeDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CustomTypeDescriptor", feature = "System+ComponentModel+CustomTypeDescriptor")]
    class CustomTypeDescriptor: __il::Il2CppObject, contract = CustomTypeDescriptor_Methods {
        implements {
            crate::System::ComponentModel::ICustomTypeDescriptor,
        }
        fields {
            pub _parent: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>,
        }
        methods {
            virtual(16) fn GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(17) fn GetClassName() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn GetComponentName() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            virtual(20) fn GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            virtual(21) fn GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            virtual(22) fn GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(23) fn GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            virtual(24) fn GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            virtual(25) fn GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            virtual(26) fn GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            virtual(27) fn GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
