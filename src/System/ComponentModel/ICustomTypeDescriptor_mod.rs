use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ICustomTypeDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ICustomTypeDescriptor", feature = "System+ComponentModel+ICustomTypeDescriptor")]
    interface ICustomTypeDescriptor, contract = ICustomTypeDescriptor_Methods {
        methods {
            virtual(0) fn GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(1) fn GetClassName() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetComponentName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            virtual(4) fn GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            virtual(5) fn GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            virtual(6) fn GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            virtual(8) fn GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            virtual(9) fn GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            virtual(10) fn GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            virtual(11) fn GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
