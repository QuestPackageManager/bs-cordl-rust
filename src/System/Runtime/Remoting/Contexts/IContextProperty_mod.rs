use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContextProperty")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContextProperty", feature = "System+Runtime+Remoting+Contexts+IContextProperty")]
    interface IContextProperty, contract = IContextProperty_Methods {
        methods {
            virtual(1) fn Freeze(newContext: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
            virtual(2) fn IsNewContextOK(newCtx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> bool;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
