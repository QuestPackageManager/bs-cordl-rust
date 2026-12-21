use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+MemoableResetException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "MemoableResetException", feature = "Org+BouncyCastle+Utilities+MemoableResetException")]
    class MemoableResetException: crate::System::InvalidCastException {
        methods {
            ctor fn New(msg: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(msg: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
