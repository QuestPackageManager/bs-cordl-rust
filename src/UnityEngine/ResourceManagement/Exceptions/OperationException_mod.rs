use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Exceptions+OperationException")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Exceptions", "OperationException", feature = "UnityEngine+ResourceManagement+Exceptions+OperationException")]
    class OperationException: crate::System::Exception {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
