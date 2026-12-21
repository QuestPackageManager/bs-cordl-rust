use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UnhandledExceptionEventArgs")]
cordl_type! {
    #[il2cpp("System", "UnhandledExceptionEventArgs", feature = "System+UnhandledExceptionEventArgs")]
    class UnhandledExceptionEventArgs: crate::System::EventArgs {
        fields {
            pub _exception: __il::Gc<__il::Il2CppObject>,
            pub _isTerminating: bool,
        }
        methods {
            ctor fn New(exception: __il::Gc<__il::Il2CppObject>, isTerminating: bool);
            inst fn _ctor(exception: __il::Gc<__il::Il2CppObject>, isTerminating: bool) = ".ctor";
            inst fn get_ExceptionObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsTerminating() -> bool;
        }
    }
}
