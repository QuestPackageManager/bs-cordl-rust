use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IExtenderListService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IExtenderListService", feature = "System+ComponentModel+Design+IExtenderListService")]
    interface IExtenderListService, contract = IExtenderListService_Methods {
        methods {
            virtual(0) fn GetExtenderProviders() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
        }
    }
}
