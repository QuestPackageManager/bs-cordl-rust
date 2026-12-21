use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DisposeHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DisposeHelper", feature = "UnityEngine+UIElements+DisposeHelper")]
    class DisposeHelper: __il::Il2CppObject {
        methods {
            static fn NotifyDisposedUsed(disposable: __il::Gc<crate::System::IDisposable>);
        }
    }
}
