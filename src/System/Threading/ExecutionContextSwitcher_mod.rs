use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ExecutionContextSwitcher")]
cordl_type! {
    #[il2cpp("System.Threading", "ExecutionContextSwitcher", feature = "System+Threading+ExecutionContextSwitcher")]
    struct ExecutionContextSwitcher {
        fields {
            pub outerEC: crate::System::Threading::ExecutionContext_Reader,
            pub outerECBelongsToScope: bool,
            pub hecsw: __il::Gc<__il::Il2CppObject>,
            pub thread: __il::Gc<crate::System::Threading::Thread>,
        }
        methods {
            inst fn Undo();
            inst fn UndoNoThrow() -> bool;
        }
    }
}
