use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBackgroundCommand")]
cordl_type! {
    #[il2cpp("", "IBackgroundCommand", feature = "IBackgroundCommand")]
    interface IBackgroundCommand, contract = IBackgroundCommand_Methods {
        methods {
            virtual(0) fn Execute() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
