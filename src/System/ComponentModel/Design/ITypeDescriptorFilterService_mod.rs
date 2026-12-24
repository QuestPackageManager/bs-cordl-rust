use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+ITypeDescriptorFilterService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "ITypeDescriptorFilterService", feature = "System+ComponentModel+Design+ITypeDescriptorFilterService")]
    interface ITypeDescriptorFilterService, contract = ITypeDescriptorFilterService_Methods {
        methods {
            virtual(0) fn FilterAttributes(component: __il::Gc<crate::System::ComponentModel::IComponent>, attributes: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            virtual(1) fn FilterEvents(component: __il::Gc<crate::System::ComponentModel::IComponent>, events: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            virtual(2) fn FilterProperties(component: __il::Gc<crate::System::ComponentModel::IComponent>, properties: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
        }
    }
}
