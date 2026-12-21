use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ConsoleCancelEventArgs")]
cordl_type! {
    #[il2cpp("System", "ConsoleCancelEventArgs", feature = "System+ConsoleCancelEventArgs")]
    class ConsoleCancelEventArgs: crate::System::EventArgs {
        fields {
            pub _type: crate::System::ConsoleSpecialKey,
            pub _Cancel_k__BackingField: bool,
        }
        methods {
            ctor fn New_1();
            ctor fn New_ConsoleSpecialKey0(_cordl_type: crate::System::ConsoleSpecialKey);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ConsoleSpecialKey0(_cordl_type: crate::System::ConsoleSpecialKey) = ".ctor";
            inst fn get_Cancel() -> bool;
        }
    }
}
