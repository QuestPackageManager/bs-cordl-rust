use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MonoAsyncCall")]
cordl_type! {
    #[il2cpp("System", "MonoAsyncCall", feature = "System+MonoAsyncCall")]
    class MonoAsyncCall: __il::Il2CppObject {
        fields {
            pub msg: __il::Gc<__il::Il2CppObject>,
            pub cb_method: crate::System::IntPtr,
            pub cb_target: __il::Gc<__il::Il2CppObject>,
            pub state: __il::Gc<__il::Il2CppObject>,
            pub res: __il::Gc<__il::Il2CppObject>,
            pub out_args: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
