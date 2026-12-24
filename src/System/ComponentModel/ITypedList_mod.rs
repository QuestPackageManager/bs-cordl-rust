use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ITypedList")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ITypedList", feature = "System+ComponentModel+ITypedList")]
    interface ITypedList, contract = ITypedList_Methods {
        methods {
            virtual(1) fn GetItemProperties(listAccessors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            virtual(0) fn GetListName(listAccessors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
