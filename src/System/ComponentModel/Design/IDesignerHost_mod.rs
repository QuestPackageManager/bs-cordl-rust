use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IDesignerHost")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IDesignerHost", feature = "System+ComponentModel+Design+IDesignerHost")]
    interface IDesignerHost, contract = IDesignerHost_Methods {
        implements {
            crate::System::IServiceProvider,
        }
        methods {
            virtual(1) fn GetDesigner(component: __il::Gc<crate::System::ComponentModel::IComponent>) -> __il::Gc<crate::System::ComponentModel::Design::IDesigner>;
            virtual(0) fn get_RootComponent() -> __il::Gc<crate::System::ComponentModel::IComponent>;
        }
    }
}
