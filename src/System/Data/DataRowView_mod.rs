use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowView")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowView", feature = "System+Data+DataRowView")]
    class DataRowView: __il::Il2CppObject {
        implements {
            crate::System::ComponentModel::ICustomTypeDescriptor,
            crate::System::ComponentModel::INotifyPropertyChanged,
        }
        fields {
            pub _dataView: __il::Gc<crate::System::Data::DataView>,
            pub _row: __il::Gc<crate::System::Data::DataRow>,
            pub _delayBeginEdit: bool,
            pub PropertyChanged: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
        }
        methods {
            inst fn CreateChildView_DataRelation1(relation: __il::Gc<crate::System::Data::DataRelation>) -> __il::Gc<crate::System::Data::DataView> = "CreateChildView";
            inst fn CreateChildView__cordl_bool0(relation: __il::Gc<crate::System::Data::DataRelation>, followParent: bool) -> __il::Gc<crate::System::Data::DataView> = "CreateChildView";
            inst fn EndEdit();
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetColumnValue(column: __il::Gc<crate::System::Data::DataColumn>) -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetRecord() -> i32;
            inst fn HasRecord() -> bool;
            ctor fn New(dataView: __il::Gc<crate::System::Data::DataView>, row: __il::Gc<crate::System::Data::DataRow>);
            inst fn RaisePropertyChangedEvent(propName: __il::Gc<__il::Il2CppString>);
            inst fn SetColumnValue(column: __il::Gc<crate::System::Data::DataColumn>, value: __il::Gc<__il::Il2CppObject>);
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetAttributes";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetClassName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetClassName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetComponentName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetComponentName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter> = "System.ComponentModel.ICustomTypeDescriptor.GetConverter";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultEvent";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultProperty";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetEditor";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetPropertyOwner";
            inst fn _ctor(dataView: __il::Gc<crate::System::Data::DataView>, row: __il::Gc<crate::System::Data::DataRow>) = ".ctor";
            inst fn get_DataView() -> __il::Gc<crate::System::Data::DataView>;
            inst fn get_IsNew() -> bool;
            inst fn get_Row() -> __il::Gc<crate::System::Data::DataRow>;
            inst fn get_RowVersionDefault() -> crate::System::Data::DataRowVersion;
        }
    }
}
