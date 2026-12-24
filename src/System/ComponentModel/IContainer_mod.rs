use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IContainer")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IContainer", feature = "System+ComponentModel+IContainer")]
    interface IContainer, contract = IContainer_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(1) fn Remove(component: __il::Gc<crate::System::ComponentModel::IComponent>);
            virtual(0) fn get_Components() -> __il::Gc<crate::System::ComponentModel::ComponentCollection>;
        }
    }
}
