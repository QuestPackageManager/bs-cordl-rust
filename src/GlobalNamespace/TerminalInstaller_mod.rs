use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TerminalInstaller")]
cordl_type! {
    #[il2cpp("", "TerminalInstaller", feature = "TerminalInstaller")]
    class TerminalInstaller: crate::Zenject::ScriptableObjectInstaller {
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
