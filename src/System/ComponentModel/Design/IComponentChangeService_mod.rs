use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IComponentChangeService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IComponentChangeService", feature = "System+ComponentModel+Design+IComponentChangeService")]
    interface IComponentChangeService, contract = IComponentChangeService_Methods {
        methods {
            virtual(0) fn OnComponentChanged(component: __il::Gc<__il::Il2CppObject>, member: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, oldValue: __il::Gc<__il::Il2CppObject>, newValue: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn OnComponentChanging(component: __il::Gc<__il::Il2CppObject>, member: __il::Gc<crate::System::ComponentModel::MemberDescriptor>);
        }
    }
}
