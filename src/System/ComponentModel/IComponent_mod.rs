use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IComponent")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IComponent", feature = "System+ComponentModel+IComponent")]
    interface IComponent, contract = IComponent_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn get_Site() -> __il::Gc<crate::System::ComponentModel::ISite>;
        }
    }
}
