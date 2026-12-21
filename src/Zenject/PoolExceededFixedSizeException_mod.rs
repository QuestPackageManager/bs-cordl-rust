use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolExceededFixedSizeException")]
cordl_type! {
    #[il2cpp("Zenject", "PoolExceededFixedSizeException", feature = "Zenject+PoolExceededFixedSizeException")]
    class PoolExceededFixedSizeException: crate::System::Exception {
        methods {
            ctor fn New(errorMessage: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(errorMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
