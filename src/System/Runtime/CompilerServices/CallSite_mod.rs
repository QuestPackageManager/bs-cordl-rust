use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallSite")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallSite", feature = "System+Runtime+CompilerServices+CallSite")]
    class CallSite: __il::Il2CppObject {
        fields {
            pub _binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>,
            pub _match: bool,
        }
        methods {
            ctor fn New(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>);
            inst fn _ctor(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>) = ".ctor";
            inst fn get_Binder() -> __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>;
        }
    }
}
