use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IDisposable")]
cordl_type! {
    #[il2cpp("System", "IDisposable", feature = "System+IDisposable")]
    interface IDisposable, contract = IDisposable_Methods {
        methods {
            virtual(0) fn Dispose();
        }
    }
}
