use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ITerminalView")]
cordl_type! {
    #[il2cpp("", "ITerminalView", feature = "ITerminalView")]
    interface ITerminalView, contract = ITerminalView_Methods {
        methods {
            virtual(0) fn SetOpen(open: bool);
        }
    }
}
