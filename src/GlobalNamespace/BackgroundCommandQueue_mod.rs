use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BackgroundCommandQueue")]
cordl_type! {
    #[il2cpp("", "BackgroundCommandQueue", feature = "BackgroundCommandQueue")]
    class BackgroundCommandQueue: __il::Il2CppObject {
        fields {
            pub _sync: __il::Gc<__il::Il2CppObject>,
            pub _commandsQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::GlobalNamespace::IBackgroundCommand>>>,
            pub _isRunning: bool,
        }
        methods {
            inst fn Enqueue(command: __il::Gc<crate::GlobalNamespace::IBackgroundCommand>);
            ctor fn New();
            inst fn RunInternal() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
