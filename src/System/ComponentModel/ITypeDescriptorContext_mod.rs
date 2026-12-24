use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ITypeDescriptorContext")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ITypeDescriptorContext", feature = "System+ComponentModel+ITypeDescriptorContext")]
    interface ITypeDescriptorContext, contract = ITypeDescriptorContext_Methods {
        implements {
            crate::System::IServiceProvider,
        }
        methods {
            virtual(0) fn get_Container() -> __il::Gc<crate::System::ComponentModel::IContainer>;
        }
    }
}
