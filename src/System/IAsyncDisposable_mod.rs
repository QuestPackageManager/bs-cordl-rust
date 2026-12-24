use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IAsyncDisposable")]
cordl_type! {
    #[il2cpp("System", "IAsyncDisposable", feature = "System+IAsyncDisposable")]
    interface IAsyncDisposable, contract = IAsyncDisposable_Methods {
        methods {
            virtual(0) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
        }
    }
}
